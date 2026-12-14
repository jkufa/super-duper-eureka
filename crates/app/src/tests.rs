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
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        app.update(cx, |app, cx| {
            app.demo(cx);
            app.select(Some(app.plan.accounts[0].id.clone()), cx);
        });
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("Delete Monthly deposit"));
        let rule = app.read(cx).current().unwrap().contributions[0].id.clone();
        window.click(gpui_kit::SharedString::from(format!("delete-{rule}")), cx);
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("Delete contribution?"));
        assert!(tree.contains("Future projections will no longer include these deposits."));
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
    cx.simulate_accessibility_activation();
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
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("Replace Workplace 401(k) ($84,500 on 2026-12-13)"));
        assert!(tree.contains("with Workplace plan ($10,500 fetched 2026-12-12)"));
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

#[gpui_kit::test]
fn accessibility_identifies_import_actions_and_reports_key_errors(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1240.), px(840.)));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("welcome-connect", cx);
        window.click("save-key", cx);
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        let error = app.read(cx).connections.warning.as_deref().unwrap();
        assert!(tree.contains(error));
        assert!(tree.contains("Client ID") && tree.contains("Consumer key"));
        app.update(cx, |app, cx| app.received(snapshot(12_000.), cx));
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("Add to plan, Workplace plan, $12,000"));
        assert!(tree.contains("fetched 2026-12-12"));
    });
}

#[gpui_kit::test]
fn accessibility_exposes_the_forecast_without_hover(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        planner.update(cx, Planner::demo);
        Root::new(planner, window, cx)
    });
    cx.simulate_resize(size(px(1240.), px(840.)));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        for text in [
            "Projected balance on ",
            "$1,970,223",
            "if returns shift",
            "Starting balance $",
            "Contributions $",
            "Interest $",
            "Effective rate ",
            "Workplace 401(k), starting balance $84,500",
            "Roth IRA, starting balance $22,100",
            "2027 monthly results, opening $",
        ] {
            assert!(tree.contains(text), "Missing {text}");
        }
    });
}

#[gpui_kit::test]
fn escape_returns_keyboard_focus_to_the_editor_trigger(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        Root::new(planner, window, cx)
    });
    cx.simulate_resize(size(px(1000.), px(650.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        for _ in 0..10 {
            window.press("tab", cx);
            if window.find("welcome-manual").focused() == Some(true) {
                break;
            }
        }
        assert_eq!(window.find("welcome-manual").focused(), Some(true));
        window.press("enter", cx);
        assert!(window.find("plan-editor").visible());
    });
    cx.update(|window, cx| {
        window.press("escape", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("welcome-manual").focused(), Some(true));
        window.press("tab", cx);
        assert_eq!(window.find("example").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn design_switching_preserves_the_active_forecast_and_plan(cx: &mut TestAppContext) {
    use crate::design::Studio;
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        Planner::bind_designs(&planner, cx);
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1000.), px(650.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("previous-design", cx);
        assert_eq!(app.read(cx).studio, Studio::Assembly);
        window.click("next-design", cx);
        assert_eq!(app.read(cx).studio, Studio::Index);
        window.click("example", cx);
        let plan = app.read(cx).plan.clone();
        let forecast = app.read(cx).forecast.clone();
        window.click("chart-growth", cx);
        for studio in Studio::ALL.into_iter().cycle().take(8) {
            assert_eq!(app.read(cx).studio, studio);
            assert!(
                window
                    .find("forecast-total")
                    .label()
                    .unwrap()
                    .contains("$1,970,223")
            );
            assert_eq!(window.find("chart-growth").selected(), Some(true));
            assert_eq!(
                window.try_find("forecast-ruler").is_some(),
                studio == Studio::Timeline
            );
            assert_eq!(
                window.try_find("forecast-allocation").is_some(),
                studio == Studio::Mosaic
            );
            assert!(window.find("next-design").bounds().right() <= px(248.));
            window.click("next-design", cx);
        }
        assert_eq!(app.read(cx).forecast, forecast);
        assert_eq!(app.read(cx).plan, plan);
        let id = plan.accounts[0].id.clone();
        window.click(gpui_kit::SharedString::from(format!("select-{id}")), cx);
        window.press("cmd-4", cx);
        assert_eq!(app.read(cx).studio, Studio::Timeline);
        assert_eq!(app.read(cx).selected.as_ref(), Some(&id));
        assert!(window.find("forecast-ruler").visible());
        window.click("add-rule", cx);
        window.press("cmd-2", cx);
        assert_eq!(app.read(cx).studio, Studio::Timeline);
        window.press("escape", cx);
    });
    cx.update(|window, cx| {
        window.press("cmd-0", cx);
        assert_eq!(app.read(cx).studio, Studio::Index);
        window.click("exit-example", cx);
        assert!(app.read(cx).plan.accounts.is_empty());
    });
}

#[gpui_kit::test]
fn design_picker_selects_a_named_design(cx: &mut TestAppContext) {
    use crate::design::Studio;
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        Planner::bind_designs(&planner, cx);
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1000.), px(650.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("design-picker", cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.press("down", cx);
        window.press("down", cx);
        window.press("enter", cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(app.read(cx).studio, Studio::Contour);
        assert!(window.find("example").visible());
    });
}
