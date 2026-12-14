use std::time::{Duration, Instant};

use gpui_kit::{Context, Entity, Task, Window, component::input::InputState, prelude::*};
use retirement_sync::{
    AccountReport, Credentials, Error, Repair, account_report, delete_credentials,
    load_credentials, portal_url, save_credentials,
};

use crate::planner::Planner;

const REFRESH_INTERVAL: Duration = Duration::from_secs(60 * 60 * 6);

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
    portal_started: Option<Instant>,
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
            portal_started: None,
            writing_key: false,
        }
    }

    pub fn due(&self) -> bool {
        self.request.is_none() && self.next.is_some_and(|next| Instant::now() >= next)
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
    Portal(String),
    Accounts(AccountReport),
    RefreshFailed(Error),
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
                portal_url(&creds, repair.as_ref()).map(Response::Portal)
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
                sync.portal_started = None;
                if self.plan.accounts.iter().any(|a| a.link.is_some()) {
                    sync.warning = Some(
                        "Refresh paused. Enter your Personal key or unlink accounts to edit balances manually.".into(),
                    );
                }
            }
            Ok(Response::Portal(url)) => {
                cx.open_url(&url);
                sync.portal_started = Some(Instant::now());
                sync.status = "Finish in your browser, then choose Refresh accounts.".into();
                sync.schedule(Duration::from_secs(60));
            }
            Ok(Response::Accounts(report)) => self.received(report, cx),
            Err(error) | Ok(Response::RefreshFailed(error)) => {
                tracing::warn!("Account refresh or setup failed");
                sync.warning = Some(error.to_string());
                sync.schedule(Duration::from_secs(60 * 30));
            }
        }
    }

    pub fn received(&mut self, report: AccountReport, cx: &mut Context<Self>) {
        let sync = &mut self.connections;
        sync.saved = true;
        sync.warning = None;
        sync.replace = false;
        sync.mapping = None;
        if report
            .available
            .iter()
            .any(|a| !sync.report.available.iter().any(|old| old.id == a.id))
            || sync
                .portal_started
                .is_some_and(|t| t.elapsed() >= Duration::from_secs(600))
        {
            sync.portal_started = None;
        }
        sync.report = report;
        sync.pending = true;
        sync.schedule(REFRESH_INTERVAL);
        sync.status = if sync.portal_started.is_some() {
            sync.schedule(Duration::from_secs(60));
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
        let missing = next.refresh(&self.connections.report.available);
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
    fn empty_discovery_keeps_the_portal_pending_and_distinguishes_connected_logins(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::design::init);
        let (planner, cx) =
            cx.add_window_view(|w, cx| Planner::new(crate::planner::today(), w, cx));
        planner.update(cx, |app, cx| {
            app.finish_request(Ok(Response::RefreshFailed(Error::Network)), cx);
            assert!(app.connections.saved);
            app.connections.portal_started = Some(Instant::now());
            app.received(AccountReport::default(), cx);
            assert!(app.connections.status.contains("browser"));
            assert!(app.connections.next.unwrap() <= Instant::now() + Duration::from_secs(60));
            app.connections.portal_started = None;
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
