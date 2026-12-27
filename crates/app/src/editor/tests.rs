use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::Root;
use gpui_kit::prelude::*;
use gpui_kit::test::{ElementSnapshot, TestWindowExt};
use gpui_kit::{Context, Entity, TestAppContext, VisualTestContext, Window, div, px, size};
use retirement_core::date::CalendarDate;
use retirement_core::scenario::{
    AccountKind, Compounding, ContributionType, GrowthCadence, GrowthKind, Placement, SalaryBasis,
};

use super::{Edit, Editor, EditorEvent};
use crate::amounts::{Amounts, HIDDEN};
use crate::model::{Growth, Link, Plan, Timing};
use crate::tests::connection;

fn today() -> CalendarDate {
    CalendarDate::new(2026, 12, 13).unwrap()
}

struct Host(Entity<Editor>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .child(self.0.clone())
    }
}

struct WindowTest<'a> {
    cx: &'a mut VisualTestContext,
    events: Rc<RefCell<Vec<Option<Plan>>>>,
}

impl<'a> WindowTest<'a> {
    fn open(cx: &'a mut TestAppContext, edit: Edit, plan: &Plan) -> Self {
        Self::open_with(cx, edit, plan, Amounts::Shown)
    }

    fn open_with(cx: &'a mut TestAppContext, edit: Edit, plan: &Plan, amounts: Amounts) -> Self {
        cx.update(|cx| {
            crate::design::init(cx);
            cx.set_global(amounts);
            cx.set_reduce_motion(true);
        });
        let events = Rc::new(RefCell::new(vec![]));
        let received = Rc::clone(&events);
        let (_, cx) = cx.add_window_view(|window, cx| {
            let editor = cx.new(|cx| Editor::new(edit, plan, today(), window, cx));
            cx.subscribe(&editor, move |_, _, event, _| {
                received.borrow_mut().push(match event {
                    EditorEvent::Save(plan) => Some(plan.as_ref().clone()),
                    EditorEvent::Cancel => None,
                });
            })
            .detach();
            let host = cx.new(|_| Host(editor));
            Root::new(host, window, cx)
        });
        cx.simulate_resize(size(px(1100.), px(840.)));
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        cx.update(TestWindowExt::render_frame);
        Self { cx, events }
    }

    fn find(&mut self, id: &'static str) -> ElementSnapshot {
        self.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(id)
        })
    }

    fn click(&mut self, id: &'static str) {
        self.cx.update(|window, cx| window.click(id, cx));
    }

    fn press(&mut self, key: &str) {
        self.cx.update(|window, cx| window.press(key, cx));
    }

    fn fill(&mut self, id: &'static str, value: &str) {
        self.click(id);
        self.press("cmd-a");
        self.press("backspace");
        self.cx.update(|window, cx| window.input(value, cx));
    }

    fn saved(&mut self) -> Plan {
        self.cx.update(|window, cx| {
            window.render_frame(cx);
            if let Some(error) = window.try_find("editor-error") {
                panic!("unexpected validation failure: {:?}", error.label());
            }
        });
        let mut events = self.events.borrow_mut();
        assert_eq!(events.len(), 1, "expected one save event");
        events.pop().unwrap().unwrap()
    }
}

#[gpui_kit::test]
fn assumptions_convert_percentages_and_pin_years_to_january(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    plan.salary.annual_raise_rate = 0.035;
    let mut editor = WindowTest::open(cx, Edit::Assumptions, &plan);
    assert_eq!(editor.find("plan-years").value(), Some("30"));
    assert_eq!(editor.find("plan-raise").value(), Some("3.5"));
    editor.fill("plan-years", "7");
    editor.fill("plan-rate", "7.1");
    editor.fill("plan-variance", "0.75");
    editor.click("compound-daily");
    editor.fill("plan-salary", "100,000.20");
    editor.press("enter");
    plan.end_date = "2033-01-01".into();
    plan.interest.annual_rate = 0.071;
    plan.interest.variance = 0.0075;
    plan.interest.compounding = Compounding::Daily;
    plan.salary.annual_base = 100_000.20;
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn new_manual_account_rejects_bad_fields_and_keeps_previous_edits(cx: &mut TestAppContext) {
    let mut editor = WindowTest::open(cx, Edit::Account(None), &Plan::empty(today()));
    editor.press("enter");
    assert!(editor.find("editor-error").visible());
    editor.fill("account-name", "My Roth");
    editor.click("account-roth");
    editor.fill("account-as-of", "2026-12-14");
    editor.click("editor-save");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("2026-12-13")
    );
    editor.fill("account-as-of", "2026-12-12");
    editor.fill("account-balance", "3,02");
    editor.press("enter");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("Balance")
    );
    editor.fill("account-balance", "$3,002.55");
    editor.fill("account-rate", "5.5%");
    editor.click("account-included");
    editor.click("editor-save");
    let plan = editor.saved();
    let [account] = &plan.accounts[..] else {
        panic!("expected one account")
    };
    assert!(!account.id.is_empty());
    assert_eq!(account.name, "My Roth");
    assert_eq!(account.kind, AccountKind::Roth);
    assert_eq!(account.balance, 3002.55);
    assert_eq!(account.balance_as_of, "2026-12-12");
    assert_eq!(account.annual_rate, Some(0.055));
    assert!(!account.included);
    assert!(account.link.is_none());
}

#[gpui_kit::test]
fn linked_account_preserves_balance_date_link_and_rules(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let account = &mut plan.accounts[1];
    account.link = Some(Link {
        fingerprint: None,
        remote_id: "remote".into(),
        received_at: "2026-12-13T01:00:00Z".into(),
        separate_days: Default::default(),
    });
    account.annual_rate = Some(0.08);
    let edit = Edit::Account(Some(account.id.clone()));
    let mut editor = WindowTest::open(cx, edit, &plan);
    editor.fill("account-name", "New name");
    editor.fill("account-balance", "456");
    editor.fill("account-as-of", "2021-01-01");
    assert_eq!(editor.find("account-balance").value(), Some("22100"));
    assert_eq!(editor.find("account-as-of").value(), Some("2026-12-13"));
    editor.fill("account-rate", "");
    editor.click("editor-save");
    plan.accounts[1].name = "New name".into();
    plan.accounts[1].annual_rate = None;
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn new_rule_keeps_salary_and_growth_percentages_in_percent_units(cx: &mut TestAppContext) {
    let plan = Plan::example(today());
    let mut editor = WindowTest::open(
        cx,
        Edit::Rule {
            account_id: plan.accounts[0].id.clone(),
            rule_id: None,
        },
        &plan,
    );
    editor.fill("rule-name", "Deferral");
    editor.click("rule-salary");
    editor.fill("rule-share", "8");
    editor.click("rule-enabled");
    editor.click("growth-percent");
    assert!(
        editor.find("rule-increase").bounds().bottom() < editor.find("editor-save").bounds().top()
    );
    editor.fill("rule-increase", "2.5");
    editor.click("increase-monthly");
    editor.click("editor-save");
    let saved = editor.saved();
    let [old, new] = &saved.accounts[0].contributions[..] else {
        panic!("expected two rules")
    };
    assert_eq!(old, &plan.accounts[0].contributions[0]);
    assert_ne!(new.id, old.id);
    assert_eq!(new.name, "Deferral");
    assert!(!new.enabled);
    assert_eq!(new.contribution_type, ContributionType::SalaryPercent);
    assert_eq!(new.salary_basis, Some(SalaryBasis::PerContribution));
    assert_eq!(new.amount, 8.);
    assert_eq!(
        new.growth,
        Some(Growth {
            kind: GrowthKind::Percent,
            amount: 2.5,
            cadence: GrowthCadence::Monthly
        })
    );
    assert_eq!(
        new.timing,
        Timing::Monthly {
            day: None,
            placement: Some(Placement::End)
        }
    );
    assert_eq!(new.start_date.as_deref(), Some("2026-12-13"));
}

#[gpui_kit::test]
fn escape_cancels_without_saving(cx: &mut TestAppContext) {
    let mut editor = WindowTest::open(cx, Edit::Account(None), &Plan::empty(today()));
    editor.fill("account-name", "A new account");
    editor.press("escape");
    assert_eq!(editor.events.borrow().as_slice(), &[None]);
}

fn edit_first_rule(plan: &Plan) -> Edit {
    Edit::Rule {
        account_id: plan.accounts[0].id.clone(),
        rule_id: Some(plan.accounts[0].contributions[0].id.clone()),
    }
}

#[gpui_kit::test]
fn changing_a_salary_rule_to_once_removes_recurring_fields(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let rule = &mut plan.accounts[0].contributions[0];
    rule.contribution_type = ContributionType::SalaryPercent;
    rule.amount = 5.;
    rule.salary_basis = Some(SalaryBasis::PerContribution);
    rule.start_date = Some(today().to_string());
    rule.end_date = Some("2030-10-04".into());
    rule.growth = Some(Growth {
        kind: GrowthKind::Flat,
        amount: 1.,
        cadence: GrowthCadence::Annual,
    });
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-once");
    assert_eq!(
        editor.find("salary-preview").label(),
        Some("$5,500.00 once at base salary")
    );
    editor.fill("rule-on", "2027-02-29");
    editor.press("enter");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("deposit date")
    );
    editor.fill("rule-on", "2028-02-29");
    editor.press("enter");
    let rule = &mut plan.accounts[0].contributions[0];
    rule.timing = Timing::OneTime {
        on: "2028-02-29".into(),
    };
    rule.salary_basis = Some(SalaryBasis::Annual);
    rule.start_date = None;
    rule.end_date = None;
    rule.growth = None;
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn annual_deposits_validate_the_month_and_allow_a_single_day_range(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let rule = &mut plan.accounts[0].contributions[0];
    rule.timing = Timing::Annual {
        month: 2,
        day: Some(28),
        placement: None,
    };
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    assert_eq!(editor.find("rule-month").value(), Some("February"));
    editor.fill("rule-day", "30");
    editor.press("enter");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("February 29")
    );
    editor.fill("rule-day", "29");
    editor.click("growth-flat");
    editor.fill("rule-increase", "100");
    editor.click("editor-save");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("start date")
    );
    editor.fill("rule-start", "2028-02-29");
    editor.fill("rule-end", "2028-02-28");
    editor.press("enter");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("before")
    );
    editor.fill("rule-end", "2028-02-29");
    editor.press("enter");
    let rule = &mut plan.accounts[0].contributions[0];
    rule.timing = Timing::Annual {
        month: 2,
        day: Some(29),
        placement: None,
    };
    rule.growth = Some(Growth {
        kind: GrowthKind::Flat,
        amount: 100.,
        cadence: GrowthCadence::Annual,
    });
    rule.start_date = Some("2028-02-29".into());
    rule.end_date = rule.start_date.clone();
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn tab_and_shift_tab_reach_buttons_without_implicitly_submitting(cx: &mut TestAppContext) {
    let plan = Plan::example(today());
    let mut editor = WindowTest::open(cx, Edit::Account(Some(plan.accounts[0].id.clone())), &plan);
    editor.press("tab");
    assert_eq!(editor.find("account-pretax").focused(), Some(true));
    editor.press("tab");
    assert_eq!(editor.find("account-roth").focused(), Some(true));
    editor.press("enter");
    assert!(editor.events.borrow().is_empty());
    editor.press("shift-tab");
    assert_eq!(editor.find("account-pretax").focused(), Some(true));
    editor.press("escape");
    assert_eq!(editor.events.borrow().as_slice(), &[None]);
}

#[gpui_kit::test]
fn short_window_scrolls_to_growth_and_keeps_save_visible(cx: &mut TestAppContext) {
    let plan = Plan::example(today());
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.cx.simulate_resize(size(px(1000.), px(480.)));
    editor.cx.update(TestWindowExt::render_frame);
    for _ in 0..20 {
        if editor.find("growth-percent").focused() == Some(true) {
            break;
        }
        editor.press("tab");
    }
    assert_eq!(editor.find("growth-percent").focused(), Some(true));
    editor.press("space");
    let growth = editor.find("rule-increase");
    let save = editor.find("editor-save");
    assert!(growth.visible());
    assert!(growth.bounds().bottom() < save.bounds().top());
    assert!(save.bounds().bottom() <= px(480.));
    editor.press("escape");
    assert_eq!(editor.events.borrow().as_slice(), &[None]);
}

#[gpui_kit::test]
fn preserve_the_original_end_date_and_warn_about_account_overrides(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    plan.end_date = "2040-07-14".into();
    plan.accounts[1].annual_rate = Some(-0.95);
    let mut editor = WindowTest::open(cx, Edit::Assumptions, &plan);
    assert_eq!(editor.find("plan-end").value(), Some("2040-07-14"));
    editor.fill("plan-variance", "5");
    editor.press("enter");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("Roth IRA")
    );
    editor.fill("plan-variance", "2");
    editor.press("enter");
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn selecting_annual_uses_the_confirmed_month_and_full_salary(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-salary");
    editor.fill("rule-share", "4.25");
    editor.click("rule-annual");
    editor.click("rule-month");
    editor.press("up");
    editor.press("escape");
    assert!(editor.events.borrow().is_empty());
    assert_eq!(editor.find("rule-month").value(), Some("December"));
    editor.click("rule-month");
    editor.press("up");
    editor.press("enter");
    assert_eq!(editor.find("rule-month").value(), Some("November"));
    editor.click("day-first");
    editor.click("editor-save");
    let rule = &mut plan.accounts[0].contributions[0];
    rule.timing = Timing::Annual {
        month: 11,
        day: None,
        placement: Some(Placement::Start),
    };
    rule.amount = 4.25;
    rule.contribution_type = ContributionType::SalaryPercent;
    rule.salary_basis = Some(SalaryBasis::PerContribution);
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn changing_frequency_back_restores_the_recurring_salary_basis(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let rule = &mut plan.accounts[0].contributions[0];
    rule.amount = 6.;
    rule.contribution_type = ContributionType::SalaryPercent;
    rule.salary_basis = Some(SalaryBasis::PerContribution);
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-once");
    editor.click("rule-monthly");
    assert_eq!(
        editor.find("salary-preview").label(),
        Some("$550.00 per deposit · $6,600.00 per year (12 deposits at base salary)")
    );
    editor.press("enter");
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn switching_growth_units_preserves_separate_values(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let rule = &mut plan.accounts[0].contributions[0];
    rule.start_date = Some(today().to_string());
    rule.growth = Some(Growth {
        kind: GrowthKind::Flat,
        amount: 100.,
        cadence: GrowthCadence::Annual,
    });
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-salary");
    assert_eq!(editor.find("rule-increase").value(), Some(""));
    editor.fill("rule-increase", "0.5");
    editor.click("growth-percent");
    assert_eq!(editor.find("rule-increase").value(), Some(""));
    editor.click("growth-flat");
    assert_eq!(editor.find("rule-increase").value(), Some("0.5"));
    editor.click("rule-flat");
    assert_eq!(editor.find("rule-increase").value(), Some("100"));
}

#[gpui_kit::test]
fn presets_fill_the_name_and_kind_then_select_the_balance(cx: &mut TestAppContext) {
    for (preset, name, kind) in [
        ("preset-401k", "401(k)", AccountKind::Pretax),
        ("preset-roth", "Roth IRA", AccountKind::Roth),
        ("preset-traditional", "Traditional IRA", AccountKind::Pretax),
        ("preset-brokerage", "Brokerage", AccountKind::Taxable),
        ("preset-hsa", "HSA", AccountKind::Other),
    ] {
        let mut editor = WindowTest::open(cx, Edit::Account(None), &Plan::empty(today()));
        editor.click(preset);
        assert_eq!(editor.find("account-name").value(), Some(name));
        editor.cx.update(|window, cx| window.input("125.75", cx));
        editor.press("enter");
        let saved = editor.saved();
        let account = &saved.accounts[0];
        assert_eq!(account.kind, kind);
        assert_eq!(account.balance, 125.75);
        assert_eq!(account.balance_as_of, today().to_string());
        assert_eq!(account.annual_rate, None);
        assert!(account.contributions.is_empty());
    }
}

#[gpui_kit::test]
fn switching_presets_respects_custom_names_and_validates_monthly_deposits(cx: &mut TestAppContext) {
    let mut editor = WindowTest::open(cx, Edit::Account(None), &Plan::empty(today()));
    editor.click("preset-401k");
    editor.click("preset-roth");
    assert_eq!(editor.find("account-name").value(), Some("Roth IRA"));
    editor.fill("account-name", "Family savings");
    editor.click("preset-brokerage");
    editor.fill("account-monthly", "-5");
    editor.press("enter");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("Monthly contribution")
    );
    editor.fill("account-monthly", "0");
    editor.press("enter");
    let plan = editor.saved();
    assert_eq!(plan.accounts[0].name, "Family savings");
    assert_eq!(plan.accounts[0].kind, AccountKind::Taxable);
    assert!(plan.accounts[0].contributions.is_empty());
}

#[gpui_kit::test]
fn monthly_deposits_do_not_backfill_an_old_manual_balance(cx: &mut TestAppContext) {
    let mut editor = WindowTest::open(cx, Edit::Account(None), &Plan::empty(today()));
    editor.click("preset-401k");
    editor.fill("account-as-of", "2026-10-31");
    editor.fill("account-monthly", "125.50");
    editor.press("enter");
    let plan = editor.saved();
    let [rule] = plan.accounts[0].contributions.as_slice() else {
        panic!("expected a single deposit rule")
    };
    assert_eq!(rule.amount, 125.50);
    assert_eq!(rule.start_date, Some(today().to_string()));
    assert_eq!(
        rule.timing,
        Timing::Monthly {
            day: None,
            placement: Some(Placement::End)
        }
    );
}

#[gpui_kit::test]
fn an_already_linked_import_cannot_be_submitted(cx: &mut TestAppContext) {
    let remote = retirement_sync::RemoteAccount {
        fingerprint: Some("existing".into()),
        id: "remote".into(),
        connection: connection(1),
        name: "Work plan".into(),
        raw_type: None,
        institution: "Fidelity".into(),
        balance: 100.,
        as_of: today().to_string(),
        received_at: "2026-12-13T00:00:00Z".into(),
    };
    let mut plan = Plan::empty(today());
    plan.attach(&remote, None).unwrap();
    let mut editor = WindowTest::open(cx, Edit::Import(remote), &plan);
    editor.cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("editor-cancel").visible());
        assert!(window.try_find("editor-save").is_none());
    });
    editor.press("enter");
    assert!(editor.events.borrow().is_empty());
}

#[gpui_kit::test]
fn choosing_paydays_updates_the_preview_and_saves_the_first_payday(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    plan.salary.annual_base = 130_000.;
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-salary");
    editor.fill("rule-share", "12");
    for (button, expected) in [
        (
            "rule-monthly",
            "$1,300.00 per deposit · $15,600.00 per year (12 deposits at base salary)",
        ),
        (
            "rule-weekly",
            "$300.00 per deposit · $15,600.00 per year (52 deposits at base salary)",
        ),
        (
            "rule-semimonthly",
            "$650.00 per deposit · $15,600.00 per year (24 deposits at base salary)",
        ),
        ("rule-annual", "$15,600.00 per year at base salary"),
        (
            "rule-biweekly",
            "$600.00 per deposit · $15,600.00 per year (26 deposits at base salary)",
        ),
    ] {
        editor.click(button);
        assert_eq!(editor.find("salary-preview").label(), Some(expected));
    }
    editor.cx.update(|window, _| {
        assert!(window.try_find("salary-basis").is_none());
        assert!(window.try_find("day-first").is_none());
    });
    editor.click("editor-save");
    assert!(
        editor
            .find("editor-error")
            .label()
            .unwrap()
            .contains("first payday")
    );
    editor.fill("rule-start", "2027-01-08");
    editor.press("enter");
    let saved = editor.saved();
    let rule = &saved.accounts[0].contributions[0];
    assert_eq!(rule.start_date.as_deref(), Some("2027-01-08"));
    assert_eq!(rule.timing, Timing::Biweekly {});
    assert_eq!(rule.salary_basis, Some(SalaryBasis::PerContribution));
    assert_eq!(rule.description(Amounts::Shown), "Biweekly · 12% of salary");
}

#[gpui_kit::test]
fn editing_a_mismatched_salary_rule_preserves_it_until_explicitly_matched(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    plan.salary.annual_base = 130_000.;
    let rule = &mut plan.accounts[0].contributions[0];
    rule.amount = 12.;
    rule.contribution_type = ContributionType::SalaryPercent;
    rule.salary_basis = Some(SalaryBasis::Biweekly);
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    assert_eq!(
        editor.find("salary-preview").label(),
        Some("$600.00 per deposit · $7,200.00 per year (12 deposits at base salary)")
    );
    editor.click("editor-save");
    assert_eq!(editor.saved(), plan);
    editor.click("match-frequency");
    assert_eq!(
        editor.find("salary-preview").label(),
        Some("$1,300.00 per deposit · $15,600.00 per year (12 deposits at base salary)")
    );
    editor.click("editor-save");
    plan.accounts[0].contributions[0].salary_basis = Some(SalaryBasis::PerContribution);
    assert_eq!(editor.saved(), plan);
}

#[test]
fn payroll_schedules_round_trip_through_the_saved_plan() {
    for (name, timing) in [
        ("weekly", Timing::Weekly {}),
        ("biweekly", Timing::Biweekly {}),
        ("semimonthly", Timing::Semimonthly {}),
    ] {
        let mut plan = Plan::example(today());
        let rule = &mut plan.accounts[0].contributions[0];
        rule.start_date = Some(today().to_string());
        rule.timing = timing;
        let file = serde_json::to_value(&plan).unwrap();
        assert_eq!(
            file["accounts"][0]["contributions"][0]["timing"],
            serde_json::json!({"frequency": name})
        );
        let restored: Plan = serde_json::from_value(file).unwrap();
        assert_eq!(restored, plan);
        let scenario = restored.scenario(today()).unwrap();
        assert_eq!(
            scenario.accounts()[0].contributions()[0]
                .timing()
                .frequency(),
            plan.accounts[0].contributions[0].timing.frequency()
        );
    }
}

#[gpui_kit::test]
fn switching_an_older_monthly_rule_to_biweekly_uses_actual_paydays(cx: &mut TestAppContext) {
    use retirement_core::project::{Band, TraceSegment, trace_account};

    let mut plan = Plan::example(today());
    plan.salary.annual_base = 130_000.;
    let account = &mut plan.accounts[0];
    account.balance_includes_deposits = true;
    account.balance_as_of = "2026-12-04".into();
    let rule = &mut account.contributions[0];
    rule.amount = 12.;
    rule.contribution_type = ContributionType::SalaryPercent;
    rule.salary_basis = Some(SalaryBasis::Biweekly);
    rule.start_date = Some("2026-11-20".into());
    rule.end_date = Some("2027-01-01".into());

    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-biweekly");
    editor.click("editor-save");
    let saved = editor.saved();
    let scenario = saved.scenario(today()).unwrap();
    let trace = trace_account(&scenario, &saved.accounts[0].id, Band::Baseline).unwrap();
    let deposits: Vec<_> = trace
        .iter()
        .flat_map(TraceSegment::deposits)
        .map(|deposit| {
            (
                deposit.date().to_string(),
                Amounts::Shown.cents(deposit.amount()),
            )
        })
        .collect();
    assert_eq!(
        deposits,
        [
            ("2026-12-18".into(), "$600.00".into()),
            ("2027-01-01".into(), "$618.00".into()),
        ]
    );
}

#[gpui_kit::test]
fn returning_to_monthly_restores_an_omitted_annual_salary_basis(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let rule = &mut plan.accounts[0].contributions[0];
    rule.amount = 5.;
    rule.contribution_type = ContributionType::SalaryPercent;
    assert_eq!(rule.salary_basis, None);
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    let saved_preview =
        Some("$5,500.00 per deposit · $66,000.00 per year (12 deposits at base salary)");
    assert_eq!(
        editor.find("saved-basis").label(),
        Some("Each saved deposit uses annual salary.")
    );
    assert_eq!(editor.find("salary-preview").label(), saved_preview);
    editor.click("rule-weekly");
    assert_eq!(
        editor.find("salary-preview").label(),
        Some("$105.77 per deposit · $5,500.00 per year (52 deposits at base salary)")
    );
    editor.click("rule-monthly");
    assert_eq!(editor.find("salary-preview").label(), saved_preview);
    editor.click("editor-save");
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn converting_a_one_time_deposit_defaults_to_the_first_day(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    plan.accounts[0].contributions[0].timing = Timing::OneTime {
        on: today().to_string(),
    };
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-monthly");
    editor.click("editor-save");
    assert_eq!(
        editor.saved().accounts[0].contributions[0].timing,
        Timing::Monthly {
            day: None,
            placement: Some(Placement::Start),
        }
    );
    editor.click("rule-annual");
    editor.click("editor-save");
    assert_eq!(
        editor.saved().accounts[0].contributions[0].timing,
        Timing::Annual {
            month: 12,
            day: None,
            placement: Some(Placement::Start),
        }
    );
}

#[gpui_kit::test]
fn a_plan_date_error_does_not_hide_the_salary_preview(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    plan.end_date = today().to_string();
    assert!(plan.scenario(today()).is_err());
    let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
    editor.click("rule-salary");
    editor.fill("rule-share", "12");
    assert_eq!(
        editor.find("salary-preview").label(),
        Some("$1,100.00 per deposit · $13,200.00 per year (12 deposits at base salary)")
    );
}

#[gpui_kit::test]
fn salary_preview_distinguishes_zero_from_invalid_salary_settings(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    for (base, message) in [
        (
            0.,
            "Set your salary in Plan assumptions to see deposit amounts.",
        ),
        (
            -1.,
            "Check your salary settings in Plan assumptions to preview deposits.",
        ),
    ] {
        plan.salary.annual_base = base;
        let mut editor = WindowTest::open(cx, edit_first_rule(&plan), &plan);
        editor.click("rule-salary");
        assert_eq!(editor.find("salary-preview").label(), Some(message));
    }
}

#[gpui_kit::test]
fn concealed_salary_is_read_only_and_saves_unchanged(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    plan.salary.annual_base = 123_456.78;
    let mut editor = WindowTest::open_with(cx, Edit::Assumptions, &plan, Amounts::Hidden);
    assert_eq!(editor.find("plan-salary").value(), Some("••••••"));
    editor.fill("plan-salary", "1");
    assert_eq!(editor.find("plan-salary").value(), Some("••••••"));
    editor.fill("plan-rate", "7");
    editor.click("editor-save");
    plan.interest.annual_rate = 0.07;
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn concealed_balance_is_read_only_and_saves_unchanged(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let edit = Edit::Account(Some(plan.accounts[0].id.clone()));
    let mut editor = WindowTest::open_with(cx, edit, &plan, Amounts::Hidden);
    editor.fill("account-balance", "1");
    assert_eq!(editor.find("account-balance").value(), Some("••••••"));
    editor.fill("account-name", "Renamed");
    editor.click("editor-save");
    plan.accounts[0].name = "Renamed".into();
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn concealed_deposit_and_growth_save_unchanged(cx: &mut TestAppContext) {
    let mut plan = Plan::example(today());
    let rule = &mut plan.accounts[0].contributions[0];
    rule.contribution_type = ContributionType::Flat;
    rule.amount = 512.25;
    rule.salary_basis = None;
    rule.start_date = Some("2026-12-31".into());
    rule.growth = Some(Growth {
        kind: GrowthKind::Flat,
        amount: 25.5,
        cadence: GrowthCadence::Annual,
    });
    let edit = edit_first_rule(&plan);
    let mut editor = WindowTest::open_with(cx, edit, &plan, Amounts::Hidden);
    editor.fill("rule-dollars", "1");
    editor.fill("rule-increase", "1");
    assert_eq!(editor.find("rule-dollars").value(), Some("••••••"));
    assert_eq!(editor.find("rule-increase").value(), Some("••••••"));
    editor.click("editor-save");
    assert_eq!(editor.saved(), plan);
}

#[gpui_kit::test]
fn typed_amounts_show_while_editing_and_hide_after_leaving_the_field(cx: &mut TestAppContext) {
    let plan = Plan::empty(today());
    let mut editor = WindowTest::open_with(cx, Edit::Account(None), &plan, Amounts::Hidden);
    editor.cx.simulate_accessibility_activation();
    assert_eq!(editor.find("account-balance").value(), Some("0"));
    editor.fill("account-name", "Demo");
    for (id, amount, next) in [
        ("account-balance", "83917", "account-name"),
        ("account-monthly", "64253", "account-balance"),
    ] {
        editor.fill(id, amount);
        assert_eq!(editor.find(id).value(), Some(amount));
        editor.click(next);
        assert_eq!(editor.find(id).value(), Some(HIDDEN));
    }
    editor.click("account-name");
    assert_eq!(editor.find("account-balance").value(), Some(HIDDEN));
    let tree = editor.cx.update(|window, cx| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    assert!(!tree.contains("83917") && !tree.contains("64253"));

    editor.click("account-balance");
    assert_eq!(editor.find("account-balance").value(), Some("83917"));
    editor.press("tab");
    assert_eq!(editor.find("account-balance").value(), Some(HIDDEN));
    editor.press("shift-tab");
    assert_eq!(editor.find("account-balance").value(), Some("83917"));

    editor.cx.deactivate_window();
    assert_eq!(editor.find("account-balance").value(), Some(HIDDEN));
    let tree = editor.cx.update(|window, _| window.debug_a11y_tree_json());
    assert!(!tree.unwrap().contains("83917"));
    editor.cx.update(|window, _| window.activate_window());
    editor.cx.run_until_parked();
    assert_eq!(editor.find("account-balance").value(), Some("83917"));
    editor.press("end");
    editor.cx.update(|window, cx| window.input("5", cx));

    editor.click("account-name");
    editor.click("editor-save");
    let saved = editor.saved();
    assert_eq!(saved.accounts[0].balance, 839_175.);
    assert_eq!(saved.accounts[0].contributions[0].amount, 64_253.);
}

#[gpui_kit::test]
fn typed_deposits_and_growth_hide_after_leaving_the_field(cx: &mut TestAppContext) {
    let plan = Plan::example(today());
    let edit = Edit::Rule {
        account_id: plan.accounts[0].id.clone(),
        rule_id: None,
    };
    let mut editor = WindowTest::open_with(cx, edit, &plan, Amounts::Hidden);
    editor.fill("rule-dollars", "731");
    editor.click("growth-flat");
    assert_eq!(editor.find("rule-dollars").value(), Some(HIDDEN));
    editor.fill("rule-increase", "29");
    editor.click("rule-name");
    assert_eq!(editor.find("rule-increase").value(), Some(HIDDEN));
    editor.click("editor-save");
    let rule = editor.saved().accounts[0].contributions[1].clone();
    assert_eq!(rule.amount, 731.);
    assert_eq!(rule.growth.unwrap().amount, 29.);
}

#[gpui_kit::test]
fn a_typed_zero_hides_like_any_other_amount(cx: &mut TestAppContext) {
    let plan = Plan::empty(today());
    let mut editor = WindowTest::open_with(cx, Edit::Account(None), &plan, Amounts::Hidden);
    editor.fill("account-name", "Demo");
    for amount in ["250", "0"] {
        editor.fill("account-balance", amount);
        editor.click("account-name");
        assert_eq!(editor.find("account-balance").value(), Some(HIDDEN));
    }
    editor.click("editor-save");
    assert_eq!(editor.saved().accounts[0].balance, 0.);
}

#[gpui_kit::test]
fn an_invalid_hidden_amount_is_shown_for_correction(cx: &mut TestAppContext) {
    let plan = Plan::empty(today());
    let mut editor = WindowTest::open_with(cx, Edit::Account(None), &plan, Amounts::Hidden);
    editor.fill("account-name", "Demo");
    editor.fill("account-balance", "12x");
    editor.click("account-name");
    editor.click("editor-save");
    assert!(editor.find("editor-error").visible());
    assert_eq!(editor.find("account-balance").value(), Some("12x"));
}

#[gpui_kit::test]
fn new_amounts_stay_editable_in_obfuscate_mode(cx: &mut TestAppContext) {
    let plan = Plan::empty(today());
    let mut editor = WindowTest::open_with(cx, Edit::Account(None), &plan, Amounts::Hidden);
    editor.fill("account-name", "Demo");
    editor.fill("account-balance", "250");
    editor.click("editor-save");
    assert_eq!(editor.saved().accounts[0].balance, 250.);
}
