use std::{
    io,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use crate::{
    amounts::Amounts,
    connections::Connections,
    design::{ChooseDesign, Design},
    editor::{Edit, Editor, EditorEvent},
    forecast::Forecast,
    model::{Account, Plan},
    store::{Settings, Store},
};
use gpui_kit::{
    Context, Entity, FocusHandle, ScrollHandle, Subscription, Task, Window, prelude::*,
};
use retirement_core::date::CalendarDate;

/// Short enough that a retry due just after a tick isn't held back much.
pub const TICK: Duration = Duration::from_secs(10);

gpui_kit::actions!(planner, [OpenSettings]);

pub fn today() -> CalendarDate {
    let date = jiff::ZonedDateTime::now().date().to_string();
    CalendarDate::parse(&date).unwrap_or_else(|| unreachable!("System date outside 0001–9999"))
}

fn localize(plan: &mut Plan, today: CalendarDate) {
    if let Ok(zone) = jiff::tz::TimeZone::try_system() {
        plan.localize(&zone, today);
    }
}

pub enum Overlay {
    Editor(Entity<Editor>, Subscription),
    Confirm(Change, FocusHandle),
    Settings(FocusHandle),
}

#[derive(Clone)]
pub enum Change {
    DeleteAccount(String),
    DeleteRule(String),
    Unlink(String),
    RemoveKey,
    Attach { remote: String, local: String },
}

impl Change {
    pub fn prompt(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::DeleteAccount(_) => (
                "Remove account?",
                "This removes the account and its contributions from this plan. Your brokerage account is unaffected.",
                "Remove account",
            ),
            Self::DeleteRule(_) => (
                "Delete contribution?",
                "Future projections will no longer include these deposits.",
                "Delete",
            ),
            Self::Unlink(_) => (
                "Stop updating this account?",
                "Keep its last balance and contribution rules as a manual account. Fidelity access is unchanged.",
                "Unlink",
            ),
            Self::RemoveKey => (
                "Remove the saved key?",
                "This removes your SnapTrade key from this Mac and stops refreshes. To revoke brokerage access, disconnect in SnapTrade as well.",
                "Remove key",
            ),
            Self::Attach { .. } => (
                "Link this Fidelity account?",
                "Use the Fidelity balance and its reporting date for this account. Keep your contribution rules, name and return assumptions.",
                "Link account",
            ),
        }
    }
}

#[derive(PartialEq)]
enum Origin {
    Edit,
    Refresh,
}

/// A plan on its way to disk. Whoever finishes it first writes it, and anyone else waits.
struct Write {
    store: Arc<Store>,
    plan: Plan,
    outcome: OnceLock<io::Result<()>>,
}

impl Write {
    fn finish(&self) -> &io::Result<()> {
        self.outcome.get_or_init(|| self.store.save(&self.plan))
    }
}

pub struct Saving {
    write: Arc<Write>,
    _task: Task<()>,
}

pub struct Planner {
    pub design: Design,
    pub plan: Plan,
    pub date: CalendarDate,
    pub selected: Option<String>,
    pub forecast: Option<Entity<Forecast>>,
    pub overlay: Option<Overlay>,
    restore_focus: Option<Subscription>,
    pub error: Option<String>,
    pub settings_error: Option<String>,
    pub connections: Connections,
    pub show_connections: bool,
    pub scroll: ScrollHandle,
    pub fatal: Option<String>,
    pub original: Option<Plan>,
    store: Option<Arc<Store>>,
    timer: Option<Task<()>>,
    pub saving: Option<Saving>,
    quitting: bool,
    _quit: Subscription,
}

impl Planner {
    pub fn start(
        stored: Result<(Store, Plan), String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let date = today();
        let mut this = Self::new(date, window, cx);
        match stored {
            Ok((store, plan)) => {
                this.restore_settings(&store, cx);
                this.store = Some(Arc::new(store));
                this.plan = plan;
                this.reload(cx);
                this.start_sync(cx);
                this.timer = Some(cx.spawn(async |this, cx| {
                    loop {
                        cx.background_executor().timer(TICK).await;
                        if this.update(cx, Planner::tick).is_err() {
                            break;
                        }
                    }
                }));
            }
            Err(message) => this.fatal = Some(message),
        }
        this
    }

    fn restore_settings(&mut self, store: &Store, cx: &mut Context<Self>) {
        match store.settings() {
            Ok(Some(settings)) => cx.set_global(settings.amounts),
            Ok(None) => {}
            Err(message) => {
                cx.set_global(Amounts::Hidden);
                self.settings_error = Some(format!(
                    "Amounts are hidden because your settings couldn’t be opened. {message}"
                ));
            }
        }
    }

    pub fn new(date: CalendarDate, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let planner = cx.weak_entity();
        gpui_kit::App::on_action(cx, move |choice: &ChooseDesign, cx| {
            let _ = planner.update(cx, |planner, cx| planner.choose_design(choice.0, cx));
        });
        let planner = cx.weak_entity();
        let handle = window.window_handle();
        gpui_kit::App::on_action(cx, move |_: &OpenSettings, cx| {
            let planner = planner.clone();
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, cx| {
                    planner.update(cx, |planner, cx| planner.open_settings(window, cx))
                });
            });
        });
        Self {
            design: Design::Index,
            plan: Plan::empty(date),
            date,
            selected: None,
            forecast: None,
            overlay: None,
            restore_focus: None,
            error: None,
            settings_error: None,
            connections: Connections::new(window, cx),
            show_connections: false,
            scroll: ScrollHandle::new(),
            fatal: None,
            original: None,
            store: None,
            timer: None,
            saving: None,
            quitting: false,
            _quit: cx.on_app_quit(|this, _| {
                this.finish_saving();
                std::future::ready(())
            }),
        }
    }

    /// macOS can end the app without asking `can_quit`, and closing the window drops the planner
    /// before the app quits, so both write a pending plan here.
    /// A refresh still waiting for an editor to close goes on top of it.
    fn finish_saving(&self) {
        let written = self
            .saving
            .as_ref()
            .and_then(|saving| match saving.write.finish() {
                Ok(()) => Some(&saving.write.plan),
                Err(_) => {
                    tracing::error!("Plan could not be saved before quitting");
                    None
                }
            });
        let Some(store) = self.store.as_ref().filter(|_| self.connections.pending()) else {
            return;
        };
        let plan = written.or(self.original.as_ref()).unwrap_or(&self.plan);
        let (mut next, _) = self.connections.refreshed(plan);
        let date = today();
        localize(&mut next, date);
        let valid = next.scenario(date).is_ok() || next.only_ended(date);
        if valid && store.save(&next).is_err() {
            tracing::error!("Refreshed balances could not be saved before quitting");
        }
    }

    pub fn can_quit(&mut self, cx: &mut Context<Self>) -> bool {
        self.quitting = self.saving.is_some() || self.connections.writing_key;
        if self.quitting {
            self.error = Some("Finishing changes before closing…".into());
            cx.notify();
        } else {
            self.finish_saving();
        }
        !self.quitting
    }

    pub fn write_finished(&mut self, success: bool, cx: &mut Context<Self>) {
        if self.quitting {
            self.error = None;
            if !success {
                self.quitting = false;
                self.error =
                    Some("Couldn’t finish saving. The app will stay open so you can retry.".into());
            } else if self.can_quit(cx) {
                cx.quit();
            }
        }
    }

    pub fn check_date(&mut self, cx: &mut Context<Self>) {
        if self.store.is_some() {
            self.advance_date(today(), cx);
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.overlay.is_some() || self.saving.is_some() || self.original.is_some() {
            return;
        }
        self.advance_date(today(), cx);
        self.apply_pending(cx);
        if self.connections.due(Instant::now()) {
            self.start_sync(cx);
        }
    }

    pub fn advance_date(&mut self, now: CalendarDate, cx: &mut Context<Self>) {
        let zone = jiff::tz::TimeZone::try_system();
        if zone.is_ok_and(|zone| self.connections.localize(&zone, now)) {
            cx.notify();
        }
        let mut plan = self.plan.clone();
        localize(&mut plan, now);
        if now != self.date || plan != self.plan {
            self.date = now;
            self.reload(cx);
        }
    }

    pub fn current(&self) -> Option<&Account> {
        let id = self.selected.as_ref()?;
        self.plan.accounts.iter().find(|a| a.id == *id)
    }

    pub fn choose_design(&mut self, design: Design, cx: &mut Context<Self>) {
        if self.design == design || self.saving.is_some() || self.overlay.is_some() {
            return;
        }
        self.design = design;
        if let Some(forecast) = &self.forecast {
            forecast.update(cx, |view, cx| view.choose_design(design, cx));
        }
        cx.notify();
    }

    pub fn select(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.show_connections = false;
        self.selected = id;
        self.scroll.set_offset(Default::default());
        self.reload(cx);
    }

    pub fn demo(&mut self, cx: &mut Context<Self>) {
        if let Some(original) = self.original.take() {
            self.plan = original;
        } else {
            self.original = Some(std::mem::replace(&mut self.plan, Plan::example(self.date)));
        }
        self.select(None, cx);
        self.apply_pending(cx);
    }

    fn project(
        &self,
        plan: &Plan,
        selected: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Result<Option<Entity<Forecast>>, String> {
        let scenario = plan.scenario(self.date)?;
        if plan.accounts.is_empty() {
            return Ok(None);
        }
        Forecast::build(scenario.into(), selected, self.design, cx).map(Some)
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        localize(&mut self.plan, self.date);
        self.forecast = match self.project(&self.plan, self.selected.as_deref(), cx) {
            Ok(view) => view,
            Err(e) => {
                self.error = Some(e);
                None
            }
        };
        cx.notify();
    }

    fn remember_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let trigger = window.focused(cx);
        self.restore_focus = Some(cx.on_focus_lost(window, move |this, window, cx| {
            if this.overlay.is_none() {
                this.restore_focus = None;
                if let Some(handle) = trigger.as_ref().filter(|handle| handle.is_rendered(window)) {
                    handle.focus(window, cx);
                } else {
                    window.focus_next(cx);
                }
            }
        }));
    }

    pub fn edit(&mut self, edit: Edit, window: &mut Window, cx: &mut Context<Self>) {
        if self.saving.is_some() || self.overlay.is_some() {
            return;
        }
        self.remember_focus(window, cx);
        let importing = matches!(edit, Edit::Import(_));
        let panel = cx.new(|cx| Editor::new(edit, &self.plan, self.date, window, cx));
        let subscription = cx.subscribe(&panel, move |this, _, event, cx| {
            if this.saving.is_some() {
                return;
            }
            match event {
                EditorEvent::Cancel => {
                    this.error = None;
                    this.dismiss(cx);
                }
                EditorEvent::Save(plan) => {
                    let mut next = plan.as_ref().clone();
                    if importing && !next.accounts.last_mut().is_some_and(|account| {
                        account.refresh(&this.connections.report.available)
                    }) {
                        this.error = Some("This Fidelity balance is no longer available. Cancel and refresh accounts.".into());
                        cx.notify();
                        return;
                    }
                    this.commit(next, cx);
                }
            }
        });
        self.error = None;
        self.overlay = Some(Overlay::Editor(panel, subscription));
        cx.notify();
    }

    pub fn confirm(&mut self, change: Change, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay.is_some() || self.saving.is_some() {
            return;
        }
        self.remember_focus(window, cx);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.overlay = Some(Overlay::Confirm(change, focus));
        cx.notify();
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.overlay = None;
        self.apply_pending(cx);
        cx.notify();
    }

    pub fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay.is_some() || self.saving.is_some() || self.fatal.is_some() {
            return;
        }
        self.remember_focus(window, cx);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.overlay = Some(Overlay::Settings(focus));
        cx.notify();
    }

    pub fn set_amounts(&mut self, amounts: Amounts, cx: &mut Context<Self>) {
        cx.set_global(amounts);
        cx.refresh_windows();
        self.settings_error = self
            .store
            .as_ref()
            .and_then(|store| store.save_settings(&Settings { amounts }).err())
            .map(|e| format!("This choice couldn’t be saved and ends when you quit. {e}"));
        cx.notify();
    }

    pub fn change(&mut self, change: &Change, cx: &mut Context<Self>) {
        let mut next = self.plan.clone();
        match change {
            Change::DeleteAccount(id) => next.accounts.retain(|a| a.id != *id),
            Change::DeleteRule(id) => {
                for a in &mut next.accounts {
                    a.contributions.retain(|r| r.id != *id);
                }
            }
            Change::Unlink(id) => {
                if let Some(a) = next.accounts.iter_mut().find(|a| a.id == *id) {
                    a.link = None;
                }
            }
            Change::RemoveKey => {
                self.overlay = None;
                self.forget(cx);
                return;
            }
            Change::Attach { remote, local } => {
                self.overlay = None;
                self.attach(remote, Some(local), cx);
                return;
            }
        }
        self.commit(next, cx);
    }

    pub fn commit(&mut self, next: Plan, cx: &mut Context<Self>) {
        self.save(next, Origin::Edit, cx);
    }

    /// Fetched balances are saved even if the projection had already ended.
    pub fn commit_refresh(&mut self, next: Plan, cx: &mut Context<Self>) {
        self.save(next, Origin::Refresh, cx);
    }

    fn save(&mut self, mut next: Plan, origin: Origin, cx: &mut Context<Self>) {
        if self.saving.is_some() {
            return;
        }
        localize(&mut next, self.date);
        let mut added = next
            .accounts
            .iter()
            .filter(|a| !self.plan.accounts.iter().any(|old| old.id == a.id));
        let first = added.next();
        let selected = match first {
            Some(_) if added.next().is_some() => None,
            Some(account) => Some(account.id.to_owned()),
            None => self
                .selected
                .as_ref()
                .filter(|id| next.accounts.iter().any(|a| a.id == **id))
                .cloned(),
        };
        let open_projection = first.is_some_and(|a| {
            a.link.is_none()
                || self
                    .connections
                    .report
                    .available
                    .iter()
                    .all(|remote| next.linked(remote).is_some())
        });
        let forecast = self.project(&next, selected.as_deref(), cx);
        if let Err(e) = &forecast
            && (origin == Origin::Edit || !next.only_ended(self.date))
        {
            self.error = Some(e.to_owned());
            cx.notify();
            return;
        }
        let projected_on = self.date;
        let apply = move |this: &mut Self, plan: Plan, cx: &mut Context<Self>| {
            this.error = None;
            this.overlay = None;
            if open_projection {
                this.show_connections = false;
            }
            if open_projection || (!this.show_connections && selected != this.selected) {
                this.scroll.set_offset(Default::default());
            }
            this.selected = selected;
            this.plan = plan;
            match forecast {
                Ok(view) if this.date == projected_on => this.forecast = view,
                Ok(_) | Err(_) => this.reload(cx),
            }
            this.apply_pending(cx);
            cx.notify();
        };
        if let Some(store) = &self.store
            && self.original.is_none()
        {
            let write = Arc::new(Write {
                store: Arc::clone(store),
                plan: next,
                outcome: OnceLock::new(),
            });
            let pending = Arc::clone(&write);
            let finished = cx.background_spawn(async move {
                pending.finish();
                pending
            });
            let task = cx.spawn(async move |this, cx| {
                let write = finished.await;
                let _ = this.update(cx, |this, cx| {
                    let result = write.finish();
                    let saved = result.is_ok();
                    this.saving = None;
                    match result {
                        Ok(()) => {
                            this.advance_date(today(), cx);
                            apply(this, write.plan.clone(), cx);
                        }
                        Err(e) => {
                            this.error = Some(format!("Changes could not be saved. {e}"));
                            cx.notify();
                        }
                    }
                    this.write_finished(saved, cx);
                });
            });
            self.saving = Some(Saving { write, _task: task });
            cx.notify();
        } else {
            apply(self, next, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::connection;
    use gpui_kit::TestAppContext;
    use retirement_sync::{AccountReport, RemoteAccount};
    use std::{env, fs};

    fn earlier() -> CalendarDate {
        CalendarDate::new(today().year() - 1, 12, 31).unwrap()
    }

    #[gpui_kit::test]
    fn completed_write_rebuilds_a_forecast_that_expired_while_saving(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Arc::new(Store::at(folder.clone()).unwrap());
        let (planner, cx) = cx.add_window_view(|w, cx| Planner::new(earlier(), w, cx));
        let mut plan = Plan::example(earlier());
        plan.end_date = today().to_string();
        planner.update(cx, |app, cx| {
            app.store = Some(Arc::clone(&store));
            app.commit(plan.clone(), cx);
            assert!(app.saving.is_some());
        });
        cx.run_until_parked();
        planner.update(cx, |app, _| {
            assert_eq!(app.date, today());
            assert!(app.saving.is_none());
            assert!(app.forecast.is_none());
            assert!(app.error.is_some());
        });
        assert_eq!(store.read(today()).unwrap(), plan);
        fs::remove_dir_all(folder).unwrap();
    }

    #[gpui_kit::test]
    fn new_day_report_arriving_before_timer_is_persisted(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Arc::new(Store::at(folder.clone()).unwrap());
        let (planner, cx) = cx.add_window_view(|w, cx| Planner::new(earlier(), w, cx));
        planner.update(cx, |app, cx| {
            app.store = Some(Arc::clone(&store));
            let mut account = RemoteAccount {
                raw_type: None,
                id: "work".into(),
                connection: connection(1),
                name: "Work".into(),
                institution: "Fidelity".into(),
                as_of: earlier().to_string(),
                received_at: format!("{}T12:00:00Z", earlier()),
                balance: 500.,
                fingerprint: None,
            };
            app.plan.attach(&account, None).unwrap();
            account.balance = 725.;
            account.as_of = today().to_string();
            account.received_at = format!("{}T12:00:00Z", today());
            app.received(
                AccountReport {
                    available: vec![account],
                    ..Default::default()
                },
                cx,
            );
            assert_eq!(app.date, today());
        });
        cx.run_until_parked();
        let persisted = store.read(today()).unwrap();
        assert_eq!(persisted.accounts[0].balance, 725.);
        assert_eq!(persisted.accounts[0].balance_as_of, today().to_string());
        fs::remove_dir_all(folder).unwrap();
    }

    #[gpui_kit::test]
    fn a_refresh_is_saved_after_the_projection_has_ended(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Arc::new(Store::at(folder.clone()).unwrap());
        let (planner, cx) = cx.add_window_view(|w, cx| Planner::new(today(), w, cx));
        let mut account = RemoteAccount {
            raw_type: None,
            id: "work".into(),
            connection: connection(1),
            name: "Work".into(),
            institution: "Fidelity".into(),
            as_of: earlier().to_string(),
            received_at: format!("{}T12:00:00Z", earlier()),
            balance: 500.,
            fingerprint: None,
        };
        planner.update(cx, |app, cx| {
            app.store = Some(Arc::clone(&store));
            app.plan.attach(&account, None).unwrap();
            app.plan.end_date = today().to_string();
            let mut edited = app.plan.clone();
            edited.accounts.clear();
            edited.interest.annual_rate = 0.05;
            app.commit(edited, cx);
            assert!(app.saving.is_none());
            account.balance = 725.;
            account.fingerprint = Some("stable".into());
            app.received(
                AccountReport {
                    available: vec![account],
                    ..Default::default()
                },
                cx,
            );
        });
        cx.run_until_parked();
        planner.update(cx, |app, _| {
            assert!(app.error.is_some());
            assert!(app.forecast.is_none());
        });
        let persisted = store.read(today()).unwrap();
        assert_eq!(persisted.accounts[0].balance, 725.);
        let link = persisted.accounts[0].link.as_ref().unwrap();
        assert_eq!(link.fingerprint.as_deref(), Some("stable"));
        fs::remove_dir_all(folder).unwrap();
    }

    #[gpui_kit::test]
    fn closing_waits_for_writes_and_a_failure_keeps_the_app_open(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Store::at(folder.clone()).unwrap();
        fs::remove_dir_all(folder).unwrap();
        let (planner, cx) = cx.add_window_view(|w, cx| Planner::new(today(), w, cx));
        planner.update(cx, |app, cx| {
            app.connections.writing_key = true;
            assert!(!app.can_quit(cx));
            app.connections.writing_key = false;
            app.write_finished(false, cx);
            assert!(!app.quitting);
            app.store = Some(Arc::new(store));
            app.commit(Plan::example(today()), cx);
            assert!(!app.can_quit(cx));
        });
        cx.run_until_parked();
        planner.update(cx, |app, cx| {
            assert!(!app.quitting);
            assert!(app.plan.accounts.is_empty());
            assert!(app.error.as_ref().unwrap().contains("retry"));
            assert!(app.can_quit(cx));
        });
    }

    #[gpui_kit::test]
    fn ending_the_app_without_asking_still_writes_the_pending_plan(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Arc::new(Store::at(folder.clone()).unwrap());
        let plan = Plan::example(today());
        let (planner, cx) = cx.add_window_view(|w, cx| Planner::new(today(), w, cx));
        planner.update(cx, |app, cx| {
            app.store = Some(Arc::clone(&store));
            app.commit(plan.clone(), cx);
        });
        assert_ne!(store.read(today()).unwrap(), plan);
        TestAppContext::update(cx, gpui_kit::App::shutdown);
        assert_eq!(store.read(today()).unwrap(), plan);
        fs::remove_dir_all(folder).unwrap();
    }

    #[gpui_kit::test]
    fn ending_the_app_saves_a_refresh_that_was_waiting_for_an_editor(cx: &mut TestAppContext) {
        cx.update(crate::design::init);
        for close_window in [false, true] {
            assert_waiting_refresh_survives(close_window, cx);
        }
    }

    fn assert_waiting_refresh_survives(close_window: bool, cx: &mut TestAppContext) {
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Arc::new(Store::at(folder.clone()).unwrap());
        let (planner, cx) = cx.add_window_view(|w, cx| Planner::new(earlier(), w, cx));
        let mut account = RemoteAccount {
            raw_type: None,
            id: "work".into(),
            connection: connection(1),
            name: "Work".into(),
            institution: "Fidelity".into(),
            as_of: earlier().to_string(),
            received_at: format!("{}T12:00:00Z", earlier()),
            balance: 500.,
            fingerprint: None,
        };
        let mut plan = Plan::empty(earlier());
        plan.attach(&account, None).unwrap();
        cx.update(|window, cx| {
            planner.update(cx, |app, cx| {
                app.store = Some(Arc::clone(&store));
                app.plan = plan;
                app.edit(Edit::Assumptions, window, cx);
                account.balance = 725.;
                account.as_of = today().to_string();
                account.received_at = jiff::Timestamp::now().to_string();
                account.fingerprint = Some("stable".into());
                app.received(
                    AccountReport {
                        available: vec![account],
                        ..Default::default()
                    },
                    cx,
                );
                assert_eq!(app.plan.accounts[0].balance, 500.);
            });
        });
        if close_window {
            assert!(planner.update(cx, Planner::can_quit));
        } else {
            TestAppContext::update(cx, gpui_kit::App::shutdown);
        }
        let persisted = store.read(today()).unwrap();
        assert_eq!(persisted.accounts[0].balance, 725.);
        assert_eq!(persisted.accounts[0].balance_as_of, today().to_string());
        assert!(persisted.accounts[0].balance_includes_deposits);
        let link = persisted.accounts[0].link.as_ref().unwrap();
        assert_eq!(link.fingerprint.as_deref(), Some("stable"));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_plan_finished_twice_is_written_once() {
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Arc::new(Store::at(folder.clone()).unwrap());
        let write = Write {
            store: Arc::clone(&store),
            plan: Plan::example(today()),
            outcome: OnceLock::new(),
        };
        assert!(write.finish().is_ok());
        let newer = Plan::empty(today());
        store.save(&newer).unwrap();
        assert!(write.finish().is_ok());
        assert_eq!(store.read(today()).unwrap(), newer);
        fs::remove_dir_all(folder).unwrap();
    }

    #[gpui_kit::test]
    fn obfuscate_mode_survives_reopening_and_unreadable_settings_hide_amounts(
        cx: &mut TestAppContext,
    ) {
        cx.update(crate::design::init);
        let folder = env::temp_dir().join(crate::model::new_id());
        let store = Arc::new(Store::at(folder.clone()).unwrap());
        let (planner, cx) = cx.add_window_view(|w, cx| Planner::new(today(), w, cx));
        planner.update(cx, |app, cx| {
            app.restore_settings(&store, cx);
            assert_eq!(Amounts::of(cx), Amounts::Shown);
            app.store = Some(Arc::clone(&store));
            for (chosen, other) in [
                (Amounts::Hidden, Amounts::Shown),
                (Amounts::Shown, Amounts::Hidden),
            ] {
                app.set_amounts(chosen, cx);
                cx.set_global(other);
                app.restore_settings(&store, cx);
                assert_eq!(Amounts::of(cx), chosen);
                assert!(app.settings_error.is_none());
            }
            fs::write(folder.join("settings.json"), b"broken").unwrap();
            app.restore_settings(&store, cx);
            assert_eq!(Amounts::of(cx), Amounts::Hidden);
            assert!(app.settings_error.is_some());
            app.set_amounts(Amounts::Shown, cx);
            assert!(app.settings_error.is_none());
            fs::remove_dir_all(&folder).unwrap();
            app.set_amounts(Amounts::Hidden, cx);
            assert_eq!(Amounts::of(cx), Amounts::Hidden);
            assert!(app.settings_error.is_some());
        });
    }
}
