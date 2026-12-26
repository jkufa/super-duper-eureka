use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

use gpui_kit::{
    Context, Entity, Subscription, Task, Window, component::input::InputState, prelude::*,
};
use retirement_sync::{
    AccountReport, Credentials, Error, RemoteAccount, Repair, account_report, delete_credentials,
    load_credentials, portal_url, save_credentials,
};

use crate::{
    model::{Account, Plan},
    planner::Planner,
};

const REFRESH_INTERVAL: Duration = Duration::from_secs(60 * 60 * 6);
const RETRY_INTERVAL: Duration = Duration::from_secs(60 * 30);
const PORTAL_INTERVAL: Duration = Duration::from_secs(60);
const PORTAL_TIMEOUT: Duration = Duration::from_secs(600);

struct Portal {
    started: Instant,
    awaiting_return: bool,
    /// Accounts that existed before sign-in, so their recovery doesn't end the wait.
    known: BTreeSet<String>,
}

pub struct Connections {
    pub client: Entity<InputState>,
    pub key: Entity<InputState>,
    pub saved: bool,
    pub replace: bool,
    pub report: AccountReport,
    pub status: String,
    pub warning: Option<String>,
    pub request: Option<Task<()>>,
    pub mapping: Option<String>,
    next: Option<Instant>,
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
            status: String::new(),
            warning: None,
            request: None,
            mapping: None,
            next: None,
            pending: false,
            portal: None,
            _activation: cx.observe_window_activation(window, |planner, window, cx| {
                if window.is_window_active()
                    && planner.overlay.is_none()
                    && planner.original.is_none()
                    && planner.saving.is_none()
                    && planner.connections.check_on_return()
                {
                    planner.start_sync(cx);
                }
            }),
            writing_key: false,
        }
    }

    fn check_on_return(&mut self) -> bool {
        self.portal.as_mut().is_some_and(|portal| {
            std::mem::take(&mut portal.awaiting_return) && portal.started.elapsed() < PORTAL_TIMEOUT
        })
    }

    pub fn due(&self) -> bool {
        self.request.is_none() && self.next.is_some_and(|next| Instant::now() >= next)
    }

    /// Reconnecting brings back accounts with expired access, so those count as new.
    fn known_accounts(&self, plan: &Plan, repairing: bool) -> BTreeSet<String> {
        let expired = |id: &str| {
            repairing
                && self
                    .report
                    .unavailable
                    .iter()
                    .any(|account| account.id == id && account.reason == Error::Disabled)
        };
        let available = self.report.available.iter().map(|a| a.id.as_str());
        let unavailable = self.report.unavailable.iter().map(|a| a.id.as_str());
        let linked = plan.accounts.iter().filter_map(Account::remote_id);
        available
            .chain(unavailable)
            .chain(linked)
            .filter(|id| !expired(id))
            .map(str::to_owned)
            .collect()
    }

    fn awaiting_portal(&self) -> bool {
        self.portal
            .as_ref()
            .is_some_and(|portal| portal.started.elapsed() < PORTAL_TIMEOUT)
    }

    fn schedule(&mut self, delay: Duration) {
        self.next = Some(Instant::now() + delay);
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
    Portal { url: String, repairing: bool },
    Accounts(AccountReport),
    RefreshFailed(Error),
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
                    repairing: repair.is_some(),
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
                sync.mapping = None;
                sync.pending = false;
                sync.portal = None;
                if self.plan.accounts.iter().any(|a| a.link.is_some()) {
                    sync.warning = Some(
                        "Refresh paused. Enter your Personal key or unlink accounts to edit balances manually.".into(),
                    );
                }
            }
            Ok(Response::Portal { url, repairing }) => {
                cx.open_url(&url);
                let known = sync.known_accounts(&self.plan, repairing);
                sync.portal = Some(Portal {
                    started: Instant::now(),
                    awaiting_return: true,
                    known,
                });
                sync.status =
                    "Finish in your browser. We’ll check for accounts when you return.".into();
                sync.schedule(PORTAL_INTERVAL);
            }
            Ok(Response::Accounts(report)) => self.received(report, cx),
            Err(error) | Ok(Response::RefreshFailed(error)) => {
                tracing::warn!("Account refresh or setup failed");
                sync.warning = Some(error.to_string());
                if sync.awaiting_portal() && transient(error) {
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

    pub fn received(&mut self, report: AccountReport, cx: &mut Context<Self>) {
        let sync = &mut self.connections;
        sync.saved = true;
        sync.warning = None;
        sync.replace = false;
        sync.mapping = None;
        sync.portal.take_if(|portal| {
            portal.started.elapsed() >= PORTAL_TIMEOUT
                || report
                    .available
                    .iter()
                    .any(|account| !portal.known.contains(&account.id))
        });
        sync.report = report;
        sync.pending = true;
        sync.schedule(REFRESH_INTERVAL);
        sync.status = if sync.portal.is_some() {
            sync.schedule(PORTAL_INTERVAL);
            "Finish in your browser. Waiting for Fidelity accounts. You can also choose Refresh accounts.".into()
        } else if sync.report.available.is_empty() && sync.report.unavailable.is_empty() {
            if sync.report.connected {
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
        self.connections.pending = false;
        let mut next = self.plan.clone();
        let missing = next.refresh(&self.connections.report);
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
        if next != self.plan {
            self.commit(next, cx);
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
    use gpui_kit::TestAppContext;
    use retirement_sync::UnavailableAccount;

    #[test]
    fn rejected_balance_access_blocks_key_replacement() {
        for reason in [Error::Authentication, Error::Forbidden, Error::Disabled] {
            let report = AccountReport {
                unavailable: vec![UnavailableAccount {
                    fingerprint: None,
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
                    known: BTreeSet::new(),
                });
                let before = Instant::now();
                app.finish_request(Ok(Response::RefreshFailed(error)), cx);
                let next = app.connections.next.unwrap();
                assert!(next >= before + expected, "{error:?}");
                assert!(next <= Instant::now() + expected, "{error:?}");
                assert_eq!(
                    app.connections.status.contains("again in a minute"),
                    expected == PORTAL_INTERVAL,
                    "{error:?}"
                );
                assert_eq!(app.connections.warning, Some(error.to_string()));
            }
        });
    }

    fn remote(id: &str) -> RemoteAccount {
        RemoteAccount {
            raw_type: None,
            fingerprint: Some(id.into()),
            id: id.into(),
            name: id.into(),
            institution: "Fidelity".into(),
            balance: 100.,
            as_of: "2026-12-12".into(),
            received_at: "2026-12-12T17:00:00Z".into(),
        }
    }

    fn failed(id: &str, reason: Error) -> UnavailableAccount {
        UnavailableAccount {
            fingerprint: Some(id.into()),
            id: id.into(),
            name: id.into(),
            institution: "Fidelity".into(),
            reason,
        }
    }

    #[gpui_kit::test]
    fn an_existing_account_recovering_does_not_end_the_wait_for_a_new_login(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        let report = |available: &[&str], unavailable| AccountReport {
            available: available.iter().copied().map(remote).collect(),
            unavailable,
            ..Default::default()
        };
        let portal = |repairing| {
            Ok(Response::Portal {
                url: "https://example.invalid".into(),
                repairing,
            })
        };
        planner.update(cx, |app, cx| {
            for first in [
                report(&["existing"], vec![]),
                report(&[], vec![failed("existing", Error::Timeout)]),
            ] {
                app.received(first, cx);
                app.finish_request(portal(false), cx);
                app.finish_request(Ok(Response::RefreshFailed(Error::Network)), cx);
                app.received(report(&[], vec![failed("existing", Error::Timeout)]), cx);
                app.received(report(&["existing"], vec![]), cx);
                assert!(app.connections.awaiting_portal());
                assert!(app.connections.next.unwrap() <= Instant::now() + PORTAL_INTERVAL);
                app.received(report(&["existing", "new"], vec![]), cx);
                assert!(!app.connections.awaiting_portal());
                assert!(app.connections.next.unwrap() > Instant::now() + RETRY_INTERVAL);
            }

            app.received(
                report(&["other"], vec![failed("existing", Error::Disabled)]),
                cx,
            );
            app.finish_request(portal(true), cx);
            app.received(
                report(&["other"], vec![failed("existing", Error::Disabled)]),
                cx,
            );
            assert!(app.connections.awaiting_portal());
            app.received(report(&["other", "existing"], vec![]), cx);
            assert!(!app.connections.awaiting_portal());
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
                known: BTreeSet::new(),
            });
            app.received(AccountReport::default(), cx);
            assert!(app.connections.check_on_return());
            assert!(!app.connections.check_on_return());
            assert!(app.connections.status.contains("browser"));
            assert!(app.connections.next.unwrap() <= Instant::now() + Duration::from_secs(60));
            app.connections.portal = None;
            app.received(
                AccountReport {
                    connected: true,
                    ..Default::default()
                },
                cx,
            );
            assert!(app.connections.status.contains("Connected"));
            assert!(app.connections.status.contains("Refresh accounts"));
        });
    }
}
