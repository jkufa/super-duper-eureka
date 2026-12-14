use crate::planner::Planner;
use gpui_kit::{AppContext, TestAppContext, base::Root, px, size, test::TestWindowExt};
use retirement_core::date::CalendarDate;
use retirement_sync::{AccountReport, RemoteAccount};

fn date() -> CalendarDate {
    CalendarDate::new(2026, 12, 13).unwrap()
}

fn snapshot(balance: f64) -> AccountReport {
    AccountReport {
        available: vec![RemoteAccount {
            fingerprint: Some("demo".into()),
            id: "retirement".into(),
            name: "Workplace plan".into(),
            institution: "Fidelity".into(),
            balance,
            as_of: "2026-12-12".into(),
            received_at: "2026-12-12T17:00:00Z".into(),
        }],
        unavailable: vec![],
        connected: true,
        repairs: vec![],
    }
}

#[gpui_kit::test]
fn full_plan_from_manual_entry_to_portfolio(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1000.), px(650.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("welcome-manual", cx);
        window.input("My retirement", cx);
        window.click("account-balance", cx);
        window.press("cmd-a", cx);
        window.input("25000", cx);
        window.click("editor-save", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("editor-error").is_none());
        assert_eq!(app.read(cx).current().unwrap().balance, 25000.);
        assert!(window.find("forecast-total").visible());
        window.click("add-rule", cx);
        assert!(window.find("plan-editor").visible());
        window.press("escape", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("include", cx);
        assert!(!app.read(cx).current().unwrap().included);
        window.click("include", cx);
        window.click("portfolio", cx);
        assert!(window.find("forecast-plot").visible());
        assert!(app.read(cx).selected.is_none());
    });
}

#[gpui_kit::test]
fn imported_balances_survive_partial_refresh_and_deferred_edits(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1100.), px(800.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("welcome-connect", cx);
        assert!(window.find("save-key").visible());
        window.click("save-key", cx);
        assert!(app.read(cx).connections.warning.is_some());
        app.update(cx, |app, cx| app.received(snapshot(12_000.), cx));
        window.render_frame(cx);
        assert!(window.find("done").bounds().top() >= px(0.));
        window.click("import-retirement", cx);
        assert_eq!(app.read(cx).plan.accounts.len(), 1);
        window.click("view-retirement", cx);
        window.click("edit-account", cx);
        app.update(cx, |app, cx| app.received(snapshot(13_000.), cx));
        assert_eq!(app.read(cx).current().unwrap().balance, 12_000.);
        window.click("editor-cancel", cx);
    });
    cx.update(|_, cx| {
        app.update(cx, Planner::apply_pending);
        assert_eq!(app.read(cx).current().unwrap().balance, 13_000.);
        app.update(cx, |app, cx| app.received(AccountReport::default(), cx));
        assert_eq!(app.read(cx).current().unwrap().balance, 13_000.);
        assert!(app.read(cx).connections.warning.is_some());
    });
}

#[test]
fn a_new_connection_to_the_same_account_requires_relinking_after_restart() {
    let mut plan = crate::model::Plan::example(date());
    let id = plan.accounts[0].id.clone();
    let remote = snapshot(500.).available.remove(0);
    plan.attach(&remote, Some(&id)).unwrap();
    let mut reopened: crate::model::Plan =
        serde_json::from_slice(&serde_json::to_vec(&plan).unwrap()).unwrap();
    let mut new = snapshot(555.).available.remove(0);
    new.id = "different".into();
    assert!(reopened.attach(&new, None).is_err());
    assert!(reopened.attach(&new, Some(&plan.accounts[1].id)).is_err());
    assert_eq!(reopened, plan);
    reopened.attach(&new, Some(&id)).unwrap();
    assert_eq!(reopened.accounts.len(), 3);
    assert_eq!(reopened.accounts[0].balance, 555.);
    assert_eq!(
        reopened.accounts[0].contributions,
        plan.accounts[0].contributions
    );
    new.fingerprint = Some("other".into());
    new.balance = 900.;
    assert_eq!(reopened.refresh(&[new]), 1);
    assert_eq!(reopened.accounts[0].balance, 555.);
}

#[test]
fn delayed_identity_excludes_only_the_duplicate_and_preserves_both_rules() {
    let mut plan = crate::model::Plan::example(date());
    let mut remotes = [
        snapshot(12_000.).available.remove(0),
        snapshot(12_000.).available.remove(0),
    ];
    remotes[1].id = "joint".into();
    let original = plan.accounts.clone();
    for (remote, local) in remotes.iter_mut().zip(&original) {
        remote.fingerprint = None;
        plan.attach(remote, Some(&local.id)).unwrap();
        remote.fingerprint = Some("joint-account".into());
    }
    assert_eq!(plan.refresh(&remotes), 0);
    assert!(plan.has_duplicate_links());
    assert!(plan.accounts[0].included);
    assert!(!plan.accounts[1].included);
    for (remote, local) in remotes.iter().zip(&original) {
        let linked = plan.linked(remote).unwrap();
        assert_eq!(linked.id, local.id);
        assert_eq!(linked.contributions, local.contributions);
    }
    let mut reopened: crate::model::Plan =
        serde_json::from_slice(&serde_json::to_vec(&plan).unwrap()).unwrap();
    assert!(reopened.scenario(date()).is_ok());
    reopened.accounts[1].included = true;
    assert!(reopened.scenario(date()).is_err());
}

#[gpui_kit::test]
fn confirmation_contains_reverse_tab_and_escape_cancels(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1100.), px(800.)));
    cx.update(|window, cx| {
        app.update(cx, |app, cx| {
            app.demo(cx);
            app.select(Some(app.plan.accounts[0].id.clone()), cx);
        });
        window.render_frame(cx);
        let rule = app.read(cx).current().unwrap().contributions[0].id.clone();
        window.click(gpui_kit::SharedString::from(format!("delete-{rule}")), cx);
        window.press("shift-tab", cx);
        assert!(
            window.find("confirm").focused() == Some(true)
                || window.find("cancel").focused() == Some(true)
        );
        window.press("escape", cx);
        assert!(app.read(cx).overlay.is_none());
        assert!(app.read(cx).current().unwrap().contributions[0].enabled);
    });
}

#[test]
fn summary_names_the_pay_basis_for_recurring_salary_rules() {
    use retirement_core::scenario::{ContributionType, SalaryBasis};
    let mut plan = crate::model::Plan::example(date());
    let rule = &mut plan.accounts[0].contributions[0];
    rule.contribution_type = ContributionType::SalaryPercent;
    rule.amount = 5.;
    rule.salary_basis = Some(SalaryBasis::Annual);
    assert_eq!(rule.description(), "Monthly · 5% of annual salary");
    rule.salary_basis = Some(SalaryBasis::Monthly);
    assert_eq!(rule.description(), "Monthly · 5% of monthly pay");
}

#[gpui_kit::test]
fn link_existing_and_change_the_deposit_cutoff_until_the_next_fetch_day(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1100.), px(800.)));
    cx.update(|window, cx| {
        app.update(cx, |app, cx| {
            app.plan = crate::model::Plan::example(date());
            app.browse(cx);
            app.received(snapshot(10_500.), cx);
        });
        let first = app.read(cx).plan.accounts[0].clone();
        window.render_frame(cx);
        window.click("map-retirement", cx);
        window.click(
            gpui_kit::SharedString::from(format!("link-retirement-{}", first.id)),
            cx,
        );
        window.click("confirm", cx);
        window.click("view-retirement", cx);
        let linked = app.read(cx).current().unwrap();
        assert_eq!(linked.id, first.id);
        assert_eq!(linked.balance, 10_500.);
        assert_eq!(linked.contributions, first.contributions);
        assert!(linked.balance_includes_deposits);
        window.click("deposit-cutoff", cx);
        app.update(cx, |app, cx| app.received(snapshot(10_510.), cx));
        assert!(!app.read(cx).current().unwrap().balance_includes_deposits);
        let mut tomorrow = snapshot(10_560.);
        tomorrow.available[0].as_of = "2026-12-13".into();
        tomorrow.available[0].received_at = "2026-12-13T17:00:00Z".into();
        app.update(cx, |app, cx| app.received(tomorrow, cx));
        assert!(app.read(cx).current().unwrap().balance_includes_deposits);
        assert_eq!(app.read(cx).plan.accounts.len(), 3);
    });
}
