use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

use gpui_kit::{
    Context, Entity, Subscription, Task, Window, component::input::InputState, prelude::*,
};
use jiff::tz::TimeZone;
use retirement_core::date::CalendarDate;
use retirement_sync::{
    AccountReport, ConnectionId, Credentials, Error, RemoteAccount, Repair, account_report,
    delete_credentials, load_credentials, portal_url, save_credentials,
};

use crate::{
    model::{Plan, fetch_day},
    planner::Planner,
};

const REFRESH_INTERVAL: Duration = Duration::from_secs(60 * 60 * 6);
const RETRY_INTERVAL: Duration = Duration::from_secs(60 * 30);
const PORTAL_INTERVAL: Duration = Duration::from_secs(60);
const PORTAL_TIMEOUT: Duration = Duration::from_secs(600);

enum SignIn {
    /// Holds the logins that existed before it, if a report had listed them.
    New(Option<BTreeSet<ConnectionId>>),
    /// Holds the login being reconnected.
    Repair(ConnectionId),
}

impl SignIn {
    /// Other logins can gain or recover accounts meanwhile, so those don't count. Without a list
    /// of earlier logins, no account proves that a new one finished.
    fn delivered(&self, report: &AccountReport) -> bool {
        report.available.iter().any(|account| match self {
            Self::New(earlier) => earlier
                .as_ref()
                .is_some_and(|logins| !logins.contains(&account.connection)),
            Self::Repair(login) => account.connection == *login,
        })
    }
}

struct Portal {
    started: Instant,
    awaiting_return: bool,
    sign_in: SignIn,
}

impl Portal {
    fn open(&self, now: Instant) -> bool {
        now < self.started + PORTAL_TIMEOUT
    }
}

pub struct Connections {
    pub client: Entity<InputState>,
    pub key: Entity<InputState>,
    pub saved: bool,
    pub replace: bool,
    pub report: AccountReport,
    reported: bool,
    pub status: String,
    pub warning: Option<String>,
    pub request: Option<Task<()>>,
    pub mapping: Option<String>,
    next: Option<Instant>,
    /// No automatic check runs before this.
    blocked_until: Option<Instant>,
    /// Fingerprints by account ID from the plan and every report. A link that is replaced or not
    /// saved yet, or a report that omits one, doesn't lose it.
    identities: BTreeMap<String, String>,
    pending: bool,
    portal: Option<Portal>,
    _activation: Subscription,
    pub writing_key: bool,
}

impl Connections {
    pub fn new(window: &mut Window, cx: &mut Context<Planner>) -> Self {
        Self {
            client: cx.new(|cx| InputState::new(window, cx).placeholder("Client ID")),
            key: cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(true)
                    .placeholder("Consumer key")
            }),
            saved: false,
            replace: false,
            report: AccountReport::default(),
            reported: false,
            status: String::new(),
            warning: None,
            request: None,
            mapping: None,
            next: None,
            blocked_until: None,
            identities: BTreeMap::new(),
            pending: false,
            portal: None,
            _activation: cx.observe_window_activation(window, |planner, window, cx| {
                if window.is_window_active()
                    && planner.overlay.is_none()
                    && planner.original.is_none()
                    && planner.saving.is_none()
                    && planner.connections.check_on_return(Instant::now())
                {
                    planner.start_sync(cx);
                }
            }),
            writing_key: false,
        }
    }

    fn check_on_return(&mut self, now: Instant) -> bool {
        let blocked = self.blocked(now);
        self.portal.as_mut().is_some_and(|portal| {
            std::mem::take(&mut portal.awaiting_return) && portal.open(now) && !blocked
        })
    }

    fn blocked(&self, now: Instant) -> bool {
        self.blocked_until.is_some_and(|until| now < until)
    }

    pub fn due(&self, now: Instant) -> bool {
        self.request.is_none() && self.next.is_some_and(|next| now >= next)
    }

    pub fn pending(&self) -> bool {
        self.pending
    }

    /// `plan` with the latest balances, and the number of linked accounts that had none.
    pub fn refreshed(&self, plan: &Plan) -> (Plan, usize) {
        let mut next = plan.clone();
        next.identify(&self.identities);
        let missing = next.refresh(&self.report);
        (next, missing)
    }

    /// Dates fetched balances like [`Plan::localize`]. Returns whether any date changed.
    pub fn localize(&mut self, zone: &TimeZone, today: CalendarDate) -> bool {
        let before = self.report.available.clone();
        for remote in &mut self.report.available {
            if let Some(day) = fetch_day(&remote.received_at, zone, today) {
                remote.as_of = day;
            }
        }
        self.report.available != before
    }

    fn awaiting_portal(&self) -> bool {
        self.portal
            .as_ref()
            .is_some_and(|portal| portal.open(Instant::now()))
    }

    fn schedule(&mut self, delay: Duration) {
        self.next = Some(Instant::now() + delay).max(self.blocked_until);
    }

    fn block(&mut self) {
        self.blocked_until = Some(Instant::now() + RETRY_INTERVAL);
    }
}

enum Job {
    Refresh,
    Save(Credentials),
    Connect(Option<Repair>),
    Forget,
}

enum Response {
    Missing,
    Removed,
    Portal {
        url: String,
        /// The login being reconnected.
        repairing: Option<ConnectionId>,
    },
    Accounts(AccountReport),
    RefreshFailed(Error),
}

/// Asking again sooner can't help with these, whether they fail one balance or the whole refresh.
fn blocks_retry(error: Error) -> bool {
    matches!(
        error,
        Error::RateLimited | Error::Authentication | Error::Forbidden
    )
}

fn transient(error: Error) -> bool {
    matches!(
        error,
        Error::Network | Error::Timeout | Error::Service | Error::InvalidResponse
    )
}

fn check_access(report: &AccountReport) -> Result<(), Error> {
    if let Some(account) = report
        .unavailable
        .iter()
        .find(|a| matches!(a.reason, Error::Authentication | Error::Forbidden))
    {
        return Err(account.reason);
    }
    Ok(())
}

impl Job {
    fn execute(self) -> Result<Response, Error> {
        match self {
            Self::Refresh => match load_credentials()? {
                None => Ok(Response::Missing),
                Some(creds) => Ok(match account_report(&creds) {
                    Ok(report) => Response::Accounts(report),
                    Err(error) => Response::RefreshFailed(error),
                }),
            },
            Self::Save(creds) => {
                let report = account_report(&creds)?;
                check_access(&report)?;
                save_credentials(&creds)?;
                Ok(Response::Accounts(report))
            }
            Self::Connect(repair) => {
                let creds = load_credentials()?.ok_or(Error::InvalidStoredCredentials)?;
                portal_url(&creds, repair.as_ref()).map(|url| Response::Portal {
                    url,
                    repairing: repair.map(|login| login.id()),
                })
            }
            Self::Forget => delete_credentials().map(|()| Response::Removed),
        }
    }
}

impl Planner {
    pub fn browse(&mut self, cx: &mut Context<Self>) {
        self.show_connections = true;
        self.scroll.set_offset(Default::default());
        self.error = None;
        cx.notify();
    }

    pub fn reset_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.connections.client = cx.new(|cx| InputState::new(window, cx).placeholder("Client ID"));
        self.connections.key = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Consumer key")
        });
    }

    pub fn authenticate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.connections.request.is_some() {
            return;
        }
        let credentials = Credentials::new(
            self.connections.client.read(cx).value().trim().to_owned(),
            self.connections.key.read(cx).value().trim().to_owned(),
        );
        match credentials {
            Ok(credentials) => {
                self.reset_inputs(window, cx);
                self.request(Job::Save(credentials), cx);
            }
            Err(e) => {
                self.connections.warning = Some(e.to_string());
                cx.notify();
            }
        }
    }

    pub fn start_sync(&mut self, cx: &mut Context<Self>) {
        self.request(Job::Refresh, cx);
    }

    pub fn connect(&mut self, repair: Option<Repair>, cx: &mut Context<Self>) {
        self.request(Job::Connect(repair), cx);
    }

    pub fn forget(&mut self, cx: &mut Context<Self>) {
        self.request(Job::Forget, cx);
    }

    fn request(&mut self, job: Job, cx: &mut Context<Self>) {
        if self.connections.request.is_some() || self.original.is_some() {
            return;
        }
        if cfg!(feature = "mosaic-preview") {
            self.connections.warning = Some("Fidelity is offline in this preview.".into());
            cx.notify();
            return;
        }
        self.connections.warning = None;
        self.connections.writing_key = matches!(job, Job::Save(_) | Job::Forget);
        self.connections.status = match job {
            Job::Save(_) => "Checking the key with SnapTrade…",
            Job::Refresh => "Checking for Fidelity accounts…",
            Job::Connect(_) => "Opening the secure connection portal…",
            Job::Forget => "Removing the key…",
        }
        .into();
        let fetch = cx.background_spawn(async move { job.execute() });
        self.connections.request = Some(cx.spawn(async move |this, cx| {
            let result = fetch.await;
            let _ = this.update(cx, |this, cx| {
                this.connections.request = None;
                let writing = this.connections.writing_key;
                this.connections.writing_key = false;
                let saved = result.is_ok();
                this.finish_request(result, cx);
                if writing {
                    this.write_finished(saved, cx);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn finish_request(&mut self, result: Result<Response, Error>, cx: &mut Context<Self>) {
        let sync = &mut self.connections;
        sync.status.clear();
        if matches!(result, Ok(Response::RefreshFailed(_))) {
            sync.saved = true;
        }
        sync.next = None;
        match result {
            Ok(Response::Missing | Response::Removed) => {
                sync.saved = false;
                sync.replace = false;
                sync.report = AccountReport::default();
                sync.reported = false;
                sync.mapping = None;
                sync.pending = false;
                sync.portal = None;
                sync.blocked_until = None;
                if self.plan.accounts.iter().any(|a| a.link.is_some()) {
                    sync.warning = Some(
                        "Refresh paused. Enter your Personal key or unlink accounts to edit balances manually.".into(),
                    );
                }
            }
            Ok(Response::Portal { url, repairing }) => {
                cx.open_url(&url);
                sync.portal = Some(Portal {
                    started: Instant::now(),
                    awaiting_return: true,
                    sign_in: repairing.map_or_else(
                        || SignIn::New(sync.reported.then(|| sync.report.logins.clone())),
                        SignIn::Repair,
                    ),
                });
                sync.status = if sync.blocked(Instant::now()) {
                    "Finish in your browser, then choose Refresh accounts."
                } else {
                    "Finish in your browser. We’ll check for accounts when you return."
                }
                .into();
                sync.schedule(PORTAL_INTERVAL);
            }
            Ok(Response::Accounts(report)) => self.received(report, cx),
            Err(error) | Ok(Response::RefreshFailed(error)) => {
                tracing::warn!("Account refresh or setup failed");
                sync.warning = Some(error.to_string());
                if blocks_retry(error) {
                    sync.block();
                }
                if sync.awaiting_portal() && transient(error) && !sync.blocked(Instant::now()) {
                    sync.status =
                        "Still waiting for Fidelity accounts. We’ll check again in a minute."
                            .into();
                    sync.schedule(PORTAL_INTERVAL);
                } else {
                    sync.schedule(RETRY_INTERVAL);
                }
            }
        }
    }

    pub fn received(&mut self, mut report: AccountReport, cx: &mut Context<Self>) {
        let sync = &mut self.connections;
        sync.saved = true;
        sync.warning = None;
        sync.replace = false;
        sync.mapping = None;
        sync.portal
            .take_if(|portal| !portal.open(Instant::now()) || portal.sign_in.delivered(&report));
        let plan = self.original.as_ref().unwrap_or(&self.plan);
        sync.identities.extend(plan.identities());
        sync.identities.extend(report.identities());
        for remote in &mut report.available {
            remote.fingerprint = sync.identities.get(&remote.id).cloned();
        }
        let blocked = report.unavailable.iter().any(|a| blocks_retry(a.reason));
        sync.report = report;
        sync.reported = true;
        sync.pending = true;
        sync.blocked_until = None;
        if blocked {
            sync.block();
        }
        sync.schedule(match (blocked, &sync.portal) {
            (true, _) => RETRY_INTERVAL,
            (false, Some(_)) => PORTAL_INTERVAL,
            (false, None) => REFRESH_INTERVAL,
        });
        sync.status = if sync.portal.is_some() {
            "Finish in your browser. Waiting for Fidelity accounts. You can also choose Refresh accounts.".into()
        } else if sync.report.available.is_empty() && sync.report.unavailable.is_empty() {
            if sync.report.connected() {
                "Connected. Account data isn’t ready yet. Choose Refresh accounts in a few minutes."
                    .into()
            } else if sync.report.repairs.is_empty() {
                "No Fidelity accounts found. Connect Fidelity, then refresh.".into()
            } else {
                "Reconnect an existing login or connect a new one.".into()
            }
        } else {
            let time = jiff::ZonedDateTime::now()
                .strftime("%b %d at %H:%M")
                .to_string();
            format!("Last checked {time}")
        };
        self.apply_pending(cx);
    }

    pub fn apply_pending(&mut self, cx: &mut Context<Self>) {
        if !self.connections.pending
            || self.overlay.is_some()
            || self.saving.is_some()
            || self.original.is_some()
        {
            return;
        }
        self.check_date(cx);
        let (next, missing) = self.connections.refreshed(&self.plan);
        if next.has_duplicate_links() {
            self.connections.warning = Some(
                concat!(
                    "The same Fidelity account was found twice. Only one copy can be included. ",
                    "Review the excluded account before removing it.",
                )
                .into(),
            );
        } else if missing > 0 {
            self.connections.warning = Some(format!(
                "{missing} linked account(s) could not refresh. Last known balances were kept."
            ));
        }
        self.connections.pending = next != self.plan;
        if self.connections.pending {
            self.commit_refresh(next, cx);
        }
        cx.notify();
    }

    pub fn suggestions(&self) -> impl Iterator<Item = &RemoteAccount> {
        self.connections
            .report
            .available
            .iter()
            .filter(|remote| self.original.is_none() && self.plan.linked(remote).is_none())
    }

    /// An account without an identity on either side can't be matched across logins.
    pub fn duplicates_possible(&self) -> bool {
        let unidentified = |fingerprint: &Option<String>| fingerprint.is_none();
        self.connections
            .report
            .available
            .iter()
            .any(|remote| unidentified(&remote.fingerprint))
            || self
                .plan
                .accounts
                .iter()
                .filter_map(|account| account.link.as_ref())
                .any(|link| unidentified(&link.fingerprint))
    }

    pub fn batch_size(&self) -> Option<usize> {
        if self.plan.accounts.iter().any(|a| {
            a.link
                .as_ref()
                .is_none_or(|link| link.fingerprint.is_none())
        }) {
            return None;
        }
        let mut seen = std::collections::BTreeSet::new();
        self.suggestions()
            .try_fold(0, |count, remote| {
                seen.insert(remote.fingerprint.as_ref()?)
                    .then_some(count + 1)
            })
            .filter(|count| *count > 1)
    }

    pub fn add_all(&mut self, cx: &mut Context<Self>) {
        if self.connections.request.is_some() || self.batch_size().is_none() {
            return;
        }
        let mut next = self.plan.clone();
        let result = self
            .suggestions()
            .try_for_each(|remote| next.attach(remote, None));
        match result {
            Ok(()) => self.commit(next, cx),
            Err(error) => {
                self.error = Some(error);
                cx.notify();
            }
        }
    }

    pub fn customize(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.connections.request.is_some() {
            return;
        }
        let remote = self.suggestions().find(|remote| remote.id == id).cloned();
        if let Some(remote) = remote {
            self.edit(crate::editor::Edit::Import(remote), window, cx);
        }
    }

    pub fn attach(&mut self, remote_id: &str, local: Option<&str>, cx: &mut Context<Self>) {
        let Some(remote) = self
            .connections
            .report
            .available
            .iter()
            .find(|r| r.id == remote_id)
        else {
            self.error = Some("Refresh accounts and try again.".into());
            cx.notify();
            return;
        };
        let mut next = self.plan.clone();
        match next.attach(remote, local) {
            Ok(()) => {
                self.connections.mapping = None;
                self.commit(next, cx);
            }
            Err(e) => {
                self.error = Some(e);
                cx.notify();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::connection;
    use gpui_kit::TestAppContext;
    use retirement_sync::UnavailableAccount;

    #[test]
    fn rejected_balance_access_blocks_key_replacement() {
        for reason in [Error::Authentication, Error::Forbidden, Error::Disabled] {
            let report = AccountReport {
                unavailable: vec![UnavailableAccount {
                    fingerprint: None,
                    connection: connection(1),
                    id: "work".into(),
                    name: "Workplace plan".into(),
                    institution: "Fidelity".into(),
                    reason,
                }],
                ..Default::default()
            };
            assert_eq!(
                check_access(&report),
                if reason == Error::Disabled {
                    Ok(())
                } else {
                    Err(reason)
                }
            );
        }
    }

    #[gpui_kit::test]
    fn a_brief_failure_during_the_portal_window_checks_again_within_a_minute(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            let expired = PORTAL_TIMEOUT + Duration::from_secs(1);
            for (error, open_for, expected) in [
                (Error::Network, Duration::ZERO, PORTAL_INTERVAL),
                (Error::Timeout, Duration::ZERO, PORTAL_INTERVAL),
                (Error::Service, Duration::ZERO, PORTAL_INTERVAL),
                (Error::InvalidResponse, Duration::ZERO, PORTAL_INTERVAL),
                (Error::RateLimited, Duration::ZERO, RETRY_INTERVAL),
                (Error::Authentication, Duration::ZERO, RETRY_INTERVAL),
                (Error::Network, expired, RETRY_INTERVAL),
            ] {
                app.connections.portal = Some(Portal {
                    started: Instant::now().checked_sub(open_for).unwrap(),
                    awaiting_return: false,
                    sign_in: first_login(),
                });
                app.connections.blocked_until = None;
                let before = Instant::now();
                app.finish_request(Ok(Response::RefreshFailed(error)), cx);
                assert_next(app, before, expected);
                assert_eq!(
                    app.connections.status.contains("again in a minute"),
                    expected == PORTAL_INTERVAL,
                    "{error:?}"
                );
                assert_eq!(app.connections.warning, Some(error.to_string()));
            }
        });
    }

    fn first_login() -> SignIn {
        SignIn::New(Some(BTreeSet::new()))
    }

    fn portal(repairing: Option<ConnectionId>) -> Result<Response, Error> {
        Ok(Response::Portal {
            url: "https://example.invalid".into(),
            repairing,
        })
    }

    fn assert_next(app: &Planner, before: Instant, delay: Duration) {
        let next = app.connections.next.unwrap();
        assert!(next >= before + delay, "{delay:?}");
        assert!(next <= Instant::now() + delay, "{delay:?}");
    }

    fn remote(id: &str, login: u8) -> RemoteAccount {
        RemoteAccount {
            raw_type: None,
            fingerprint: Some(id.into()),
            id: id.into(),
            connection: connection(login),
            name: id.into(),
            institution: "Fidelity".into(),
            balance: 100.,
            as_of: "2026-12-12".into(),
            received_at: "2026-12-12T17:00:00Z".into(),
        }
    }

    fn failed(id: &str, login: u8, reason: Error) -> UnavailableAccount {
        UnavailableAccount {
            fingerprint: Some(id.into()),
            id: id.into(),
            connection: connection(login),
            name: id.into(),
            institution: "Fidelity".into(),
            reason,
        }
    }

    #[test]
    fn the_portal_window_closes_at_exactly_ten_minutes() {
        let started = Instant::now();
        let portal = Portal {
            started,
            awaiting_return: false,
            sign_in: first_login(),
        };
        assert!(portal.open(started + PORTAL_TIMEOUT - Duration::from_nanos(1)));
        assert!(!portal.open(started + PORTAL_TIMEOUT));
        assert!(!portal.open(started + PORTAL_TIMEOUT + Duration::from_nanos(1)));
    }

    #[gpui_kit::test]
    fn a_retry_due_just_after_a_tick_runs_soon_after(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, _| {
            let tick = Instant::now();
            let due = tick + Duration::from_secs(61);
            app.connections.next = Some(due);
            assert!(!app.connections.due(due - Duration::from_nanos(1)));
            assert!(app.connections.due(due));
            let retry = (1..)
                .map(|n| tick + crate::planner::TICK * n)
                .find(|now| app.connections.due(*now))
                .unwrap();
            assert!(retry - tick <= Duration::from_secs(75));
        });
    }

    #[gpui_kit::test]
    fn a_blocked_balance_waits_half_an_hour_while_the_portal_is_open(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            for (reason, expected) in [
                (Error::RateLimited, RETRY_INTERVAL),
                (Error::Authentication, RETRY_INTERVAL),
                (Error::Forbidden, RETRY_INTERVAL),
                (Error::Timeout, PORTAL_INTERVAL),
                (Error::Disabled, PORTAL_INTERVAL),
            ] {
                app.connections.portal = Some(Portal {
                    started: Instant::now(),
                    awaiting_return: false,
                    sign_in: first_login(),
                });
                let before = Instant::now();
                app.received(
                    AccountReport {
                        unavailable: vec![failed("work", 1, reason)],
                        ..Default::default()
                    },
                    cx,
                );
                assert_next(app, before, expected);
            }
        });
    }

    fn report(logins: &[u8], available: &[(&str, u8)]) -> AccountReport {
        AccountReport {
            logins: logins.iter().copied().map(connection).collect(),
            available: available.iter().map(|(id, n)| remote(id, *n)).collect(),
            ..Default::default()
        }
    }

    #[gpui_kit::test]
    fn only_a_login_that_did_not_exist_before_ends_the_wait_for_a_new_one(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        let failing = || AccountReport {
            unavailable: vec![failed("old", 1, Error::Timeout)],
            ..report(&[1], &[])
        };
        planner.update(cx, |app, cx| {
            for first in [report(&[1], &[("old", 1)]), report(&[1], &[]), failing()] {
                app.received(first, cx);
                app.finish_request(portal(None), cx);
                app.finish_request(Ok(Response::RefreshFailed(Error::Network)), cx);
                for existing in [
                    failing(),
                    report(&[1], &[("old", 1), ("opened", 1)]),
                    report(&[1, 2], &[("old", 1)]),
                ] {
                    app.received(existing, cx);
                    assert!(app.connections.awaiting_portal());
                    assert!(app.connections.next.unwrap() <= Instant::now() + PORTAL_INTERVAL);
                }
                app.received(report(&[1, 2], &[("old", 1), ("new", 2)]), cx);
                assert!(!app.connections.awaiting_portal());
                assert!(app.connections.next.unwrap() > Instant::now() + RETRY_INTERVAL);
            }
        });
    }

    #[gpui_kit::test]
    fn a_failed_first_refresh_keeps_checking_for_the_whole_portal_window(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            app.finish_request(Ok(Response::RefreshFailed(Error::Network)), cx);
            app.finish_request(portal(None), cx);
            let before = Instant::now();
            app.received(report(&[1], &[("linked", 1), ("unlinked", 1)]), cx);
            assert!(app.connections.awaiting_portal());
            assert_next(app, before, PORTAL_INTERVAL);

            app.finish_request(portal(None), cx);
            app.received(report(&[1, 2], &[("linked", 1), ("new", 2)]), cx);
            assert!(!app.connections.awaiting_portal());

            app.finish_request(Ok(Response::Removed), cx);
            app.finish_request(portal(None), cx);
            app.received(report(&[1], &[("linked", 1)]), cx);
            assert!(app.connections.awaiting_portal());
        });
    }

    #[gpui_kit::test]
    fn a_reconnect_waits_for_its_own_login(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            for listed in [vec![failed("b", 2, Error::Disabled)], vec![]] {
                let disabled = |available: &[(&str, u8)]| AccountReport {
                    unavailable: listed.clone(),
                    ..report(&[1, 2], available)
                };
                app.received(disabled(&[("a", 1)]), cx);
                app.finish_request(portal(Some(connection(2))), cx);
                app.received(disabled(&[("a", 1), ("opened", 1)]), cx);
                assert!(app.connections.awaiting_portal());
                app.received(report(&[1, 2], &[("a", 1), ("b", 2)]), cx);
                assert!(!app.connections.awaiting_portal());
            }
        });
    }

    #[gpui_kit::test]
    fn no_automatic_check_interrupts_a_half_hour_wait(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            let limited = || AccountReport {
                unavailable: vec![failed("work", 1, Error::RateLimited)],
                ..Default::default()
            };
            app.finish_request(portal(None), cx);
            let before = Instant::now();
            app.received(limited(), cx);
            assert!(!app.connections.check_on_return(Instant::now()));
            assert_next(app, before, RETRY_INTERVAL);

            app.finish_request(portal(None), cx);
            assert!(app.connections.next.unwrap() >= before + RETRY_INTERVAL);
            assert!(app.connections.status.contains("choose Refresh accounts"));
            assert!(!app.connections.check_on_return(Instant::now()));
            app.finish_request(Ok(Response::RefreshFailed(Error::Network)), cx);
            assert!(app.connections.next.unwrap() >= before + RETRY_INTERVAL);
            assert!(!app.connections.status.contains("again in a minute"));

            let until = app.connections.blocked_until.unwrap();
            assert!(app.connections.blocked(until - Duration::from_nanos(1)));
            assert!(!app.connections.blocked(until));

            app.received(AccountReport::default(), cx);
            app.finish_request(portal(None), cx);
            assert!(app.connections.status.contains("when you return"));
            assert!(app.connections.check_on_return(Instant::now()));
        });
    }

    #[gpui_kit::test]
    fn a_blocked_balance_waits_half_an_hour_without_a_portal(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            for (reason, delay) in [
                (Error::RateLimited, RETRY_INTERVAL),
                (Error::Timeout, REFRESH_INTERVAL),
            ] {
                app.received(AccountReport::default(), cx);
                app.finish_request(portal(None), cx);
                let before = Instant::now();
                app.received(
                    AccountReport {
                        available: vec![remote("new", 2)],
                        unavailable: vec![failed("work", 1, reason)],
                        ..Default::default()
                    },
                    cx,
                );
                assert!(!app.connections.awaiting_portal());
                assert_next(app, before, delay);
            }
        });
    }

    #[gpui_kit::test]
    fn empty_discovery_keeps_the_portal_pending_and_distinguishes_connected_logins(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            app.finish_request(Ok(Response::RefreshFailed(Error::Network)), cx);
            assert!(app.connections.saved);
            app.connections.portal = Some(Portal {
                started: Instant::now(),
                awaiting_return: true,
                sign_in: first_login(),
            });
            app.received(AccountReport::default(), cx);
            assert!(app.connections.check_on_return(Instant::now()));
            assert!(!app.connections.check_on_return(Instant::now()));
            assert!(app.connections.status.contains("browser"));
            assert!(app.connections.next.unwrap() <= Instant::now() + Duration::from_secs(60));
            app.connections.portal = None;
            app.received(
                AccountReport {
                    logins: [connection(1)].into(),
                    ..Default::default()
                },
                cx,
            );
            assert!(app.connections.status.contains("Connected"));
            assert!(app.connections.status.contains("Refresh accounts"));
        });
    }
}
