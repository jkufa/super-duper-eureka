use std::{sync::Arc, time::Duration};

use crate::{
    connections::Connections,
    design::{ChooseDesign, Design},
    editor::{Edit, Editor, EditorEvent},
    forecast::Forecast,
    model::{Account, Plan},
    store::Store,
};
use gpui_kit::{
    Context, Entity, FocusHandle, ScrollHandle, Subscription, Task, Window, prelude::*,
};
use retirement_core::date::CalendarDate;

pub fn today() -> CalendarDate {
    let date = jiff::ZonedDateTime::now().date().to_string();
    CalendarDate::parse(&date).unwrap_or_else(|| unreachable!("System date outside 0001–9999"))
}

pub enum Overlay {
    Editor(Entity<Editor>, Subscription),
    Confirm(Change, FocusHandle),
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

pub struct Planner {
    pub design: Design,
    pub plan: Plan,
    pub date: CalendarDate,
    pub selected: Option<String>,
    pub forecast: Option<Entity<Forecast>>,
    pub overlay: Option<Overlay>,
    restore_focus: Option<Subscription>,
    pub error: Option<String>,
    pub connections: Connections,
    pub show_connections: bool,
    pub scroll: ScrollHandle,
    pub fatal: Option<String>,
    pub original: Option<Plan>,
    store: Option<Arc<Store>>,
    timer: Option<Task<()>>,
    pub saving: Option<Task<()>>,
    quitting: bool,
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
                this.store = Some(Arc::new(store));
                this.plan = plan;
                this.reload(cx);
                this.start_sync(cx);
                this.timer = Some(cx.spawn(async |this, cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_secs(60))
                            .await;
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

    pub fn new(date: CalendarDate, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let planner = cx.weak_entity();
        gpui_kit::App::on_action(cx, move |choice: &ChooseDesign, cx| {
            let _ = planner.update(cx, |planner, cx| planner.choose_design(choice.0, cx));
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
            connections: Connections::new(window, cx),
            show_connections: false,
            scroll: ScrollHandle::new(),
            fatal: None,
            original: None,
            store: None,
            timer: None,
            saving: None,
            quitting: false,
        }
    }

    pub fn can_quit(&mut self, cx: &mut Context<Self>) -> bool {
        self.quitting = self.saving.is_some() || self.connections.writing_key;
        if self.quitting {
            self.error = Some("Finishing changes before closing…".into());
            cx.notify();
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
        if self.connections.due() {
            self.start_sync(cx);
        }
    }

    pub fn advance_date(&mut self, now: CalendarDate, cx: &mut Context<Self>) {
        if now != self.date {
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
                    this.overlay = None;
                    this.error = None;
                    this.apply_pending(cx);
                    cx.notify();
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
        if self.saving.is_some() {
            return;
        }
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
        let forecast = match self.project(&next, selected.as_deref(), cx) {
            Ok(view) => view,
            Err(e) => {
                self.error = Some(e);
                cx.notify();
                return;
            }
        };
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
            if this.date != projected_on {
                this.reload(cx);
            } else {
                this.forecast = forecast;
            }
            this.apply_pending(cx);
            cx.notify();
        };
        if let Some(store) = &self.store
            && self.original.is_none()
        {
            let store = Arc::clone(store);
            let write = cx.background_spawn(async move { store.save(&next).map(|()| next) });
            self.saving = Some(cx.spawn(async move |this, cx| {
                let result = write.await;
                let _ = this.update(cx, |this, cx| {
                    let saved = result.is_ok();
                    this.saving = None;
                    match result {
                        Ok(plan) => {
                            this.advance_date(today(), cx);
                            apply(this, plan, cx);
                        }
                        Err(e) => {
                            this.error = Some(format!("Changes could not be saved. {e}"));
                            cx.notify();
                        }
                    }
                    this.write_finished(saved, cx);
                });
            }));
            cx.notify();
        } else {
            apply(self, next, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
