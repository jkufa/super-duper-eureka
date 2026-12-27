use crate::amounts::Amounts;
use crate::planner::Planner;
use gpui_kit::{AppContext, TestAppContext, base::Root, px, size, test::TestWindowExt};
use retirement_core::date::CalendarDate;
use retirement_sync::{AccountReport, ConnectionId, RemoteAccount, UnavailableAccount};

fn date() -> CalendarDate {
    CalendarDate::new(2026, 12, 13).unwrap()
}

pub fn connection(n: u8) -> ConnectionId {
    serde_json::from_str(&format!("\"00000000-0000-4000-8000-{n:012}\"")).unwrap()
}

fn snapshot(balance: f64) -> AccountReport {
    AccountReport {
        available: vec![RemoteAccount {
            raw_type: None,
            fingerprint: Some("demo".into()),
            id: "retirement".into(),
            connection: connection(1),
            name: "Workplace plan".into(),
            institution: "Fidelity".into(),
            balance,
            as_of: "2026-12-12".into(),
            received_at: "2026-12-12T17:00:00Z".into(),
        }],
        unavailable: vec![],
        logins: [connection(1)].into(),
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
        window.render_frame(cx);
        assert!(window.find("forecast-total").visible());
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
    let other = AccountReport {
        available: vec![new],
        ..Default::default()
    };
    assert_eq!(reopened.refresh(&other), 1);
    assert_eq!(reopened.accounts[0].balance, 555.);
}

#[gpui_kit::test]
fn a_replacement_login_offers_relink_and_never_doubles_the_account(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1100.), px(900.)));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        let mut old = snapshot(10_000.).available.remove(0);
        old.fingerprint = None;
        let mut report = snapshot(10_000.);
        report.available[0].id = "replacement".into();
        app.update(cx, |app, cx| {
            app.plan.attach(&old, None).unwrap();
            app.browse(cx);
            app.received(report.clone(), cx);
        });
        window.render_frame(cx);
        assert!(window.find("import-replacement").visible());
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("Check for duplicates across logins"));

        report.unavailable = vec![UnavailableAccount {
            fingerprint: Some("demo".into()),
            id: old.id.clone(),
            connection: connection(1),
            name: old.name.clone(),
            institution: old.institution.clone(),
            reason: retirement_sync::Error::Disabled,
        }];
        app.update(cx, |app, cx| app.received(report, cx));
        window.render_frame(cx);
        assert_eq!(app.read(cx).suggestions().count(), 0);
        assert!(window.try_find("import-replacement").is_none());
        window.click("relink-replacement", cx);
        window.render_frame(cx);
        window.click("confirm", cx);
        let accounts = &app.read(cx).plan.accounts;
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].remote_id(), Some("replacement"));
        assert_eq!(accounts[0].balance, 10_000.);
    });
}

#[gpui_kit::test]
fn a_replacement_found_while_the_projection_is_expired_is_matched_once_extended(
    cx: &mut TestAppContext,
) {
    cx.update(crate::design::init);
    let (planner, cx) = cx.add_window_view(|window, cx| Planner::new(date(), window, cx));
    let mut old = snapshot(10_000.).available.remove(0);
    old.fingerprint = None;
    let mut report = snapshot(10_000.);
    report.available[0].id = "replacement".into();
    report.unavailable = vec![UnavailableAccount {
        fingerprint: Some("demo".into()),
        id: old.id.clone(),
        connection: connection(1),
        name: old.name.clone(),
        institution: old.institution.clone(),
        reason: retirement_sync::Error::Disabled,
    }];
    planner.update(cx, |app, cx| {
        app.plan.attach(&old, None).unwrap();
        app.plan.end_date = date().to_string();
        app.received(report, cx);
        assert!(app.error.is_some());
        app.attach("replacement", None, cx);
        assert_eq!(app.plan.accounts.len(), 1);

        let mut extended = app.plan.clone();
        extended.end_date = "2056-01-01".into();
        app.commit(extended, cx);
        assert_eq!(app.suggestions().count(), 0);
        app.attach("replacement", None, cx);
        assert_eq!(app.plan.accounts.len(), 1);
    });
}

#[gpui_kit::test]
fn an_identity_seen_while_the_plan_could_not_change_survives_later_reports(
    cx: &mut TestAppContext,
) {
    cx.update(crate::design::init);
    let mut old = snapshot(10_000.).available.remove(0);
    old.fingerprint = None;
    let mut replacement = snapshot(10_000.);
    replacement.available[0].id = "replacement".into();
    let identified = AccountReport {
        unavailable: vec![UnavailableAccount {
            fingerprint: Some("demo".into()),
            id: old.id.clone(),
            connection: connection(1),
            name: old.name.clone(),
            institution: old.institution.clone(),
            reason: retirement_sync::Error::Disabled,
        }],
        ..Default::default()
    };
    let mut both = identified.clone();
    both.available = replacement.available.clone();
    let mut unidentified = replacement.clone();
    unidentified.available[0].fingerprint = None;
    let (planner, cx) = cx.add_window_view(|window, cx| Planner::new(date(), window, cx));
    planner.update(cx, |app, cx| {
        for (first, second) in [(identified, replacement), (both, unidentified)] {
            app.plan = crate::model::Plan::empty(date());
            app.plan.attach(&old, None).unwrap();
            app.demo(cx);
            app.received(first, cx);
            app.received(second, cx);
            app.demo(cx);
            assert_eq!(app.suggestions().count(), 0);
            app.attach("replacement", None, cx);
            assert_eq!(app.plan.accounts.len(), 1);
        }
    });
}

#[gpui_kit::test]
fn relinking_does_not_offer_the_previous_login_as_a_new_account(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (planner, cx) = cx.add_window_view(|window, cx| Planner::new(date(), window, cx));
    let mut report = snapshot(10_000.);
    let mut replacement = report.available[0].clone();
    replacement.id = "replacement".into();
    planner.update(cx, |app, cx| {
        app.plan.attach(&report.available[0], None).unwrap();
        report.available[0].fingerprint = None;
        report.available.push(replacement);
        app.received(report, cx);
        let local = app.plan.accounts[0].id.clone();
        app.attach("replacement", Some(&local), cx);
        assert_eq!(app.plan.accounts[0].remote_id(), Some("replacement"));
        assert_eq!(app.suggestions().count(), 0);
        app.attach("retirement", None, cx);
        assert_eq!(app.plan.accounts.len(), 1);
    });
}

#[gpui_kit::test]
fn a_time_zone_change_on_the_same_date_updates_the_fidelity_screen(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (planner, cx) = cx.add_window_view(|window, cx| Planner::new(date(), window, cx));
    let mut report = snapshot(10_000.);
    report.available[0].received_at = "2026-12-11T12:00:00Z".into();
    planner.update(cx, |app, cx| {
        app.plan.attach(&report.available[0], None).unwrap();
        app.received(report, cx);
        for shown in ["2026-12-09", "2026-12-14"] {
            app.connections.report.available[0].as_of = shown.into();
            app.advance_date(date(), cx);
            assert_eq!(
                app.connections.report.available[0].as_of,
                app.plan.accounts[0].balance_as_of
            );
        }
    });
}

#[gpui_kit::test]
fn a_time_zone_change_on_the_same_date_updates_the_balance_day(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (planner, cx) = cx.add_window_view(|window, cx| Planner::new(date(), window, cx));
    let mut remote = snapshot(10_000.).available.remove(0);
    remote.received_at = "2026-12-11T12:00:00Z".into();
    remote.as_of = "2026-12-10".into();
    planner.update(cx, |app, cx| {
        app.plan.attach(&remote, None).unwrap();
        app.advance_date(date(), cx);
        assert_ne!(app.plan.accounts[0].balance_as_of, "2026-12-10");
        assert!(app.forecast.is_some());
    });
}

#[test]
fn an_unavailable_row_never_replaces_a_known_identity() {
    let mut plan = crate::model::Plan::empty(date());
    let remote = snapshot(500.).available.remove(0);
    plan.attach(&remote, None).unwrap();
    let before = plan.clone();
    let report = AccountReport {
        unavailable: vec![UnavailableAccount {
            fingerprint: Some("other".into()),
            id: remote.id,
            connection: connection(1),
            name: remote.name,
            institution: remote.institution,
            reason: retirement_sync::Error::Disabled,
        }],
        ..Default::default()
    };
    assert_eq!(plan.refresh(&report), 1);
    assert_eq!(plan, before);
}

#[gpui_kit::test]
fn a_fetched_balance_dated_tomorrow_after_travel_still_projects(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (planner, cx) = cx.add_window_view(|window, cx| Planner::new(date(), window, cx));
    let mut remote = snapshot(10_000.).available.remove(0);
    remote.received_at = "2026-12-12T12:00:00Z".into();
    remote.as_of = "2026-12-14".into();
    planner.update(cx, |app, cx| {
        app.plan.attach(&remote, None).unwrap();
        assert!(app.plan.scenario(date()).is_err());
        app.select(None, cx);
        assert_eq!(app.error, None);
        assert!(app.forecast.is_some());

        app.plan = crate::model::Plan::empty(date());
        app.commit(
            {
                let mut next = app.plan.clone();
                next.attach(&remote, None).unwrap();
                next
            },
            cx,
        );
        assert_eq!(app.error, None);
        assert_eq!(app.plan.accounts.len(), 1);
    });
}

#[gpui_kit::test]
fn the_sidebar_dates_a_balance_that_is_older_than_today(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        let mut plan = crate::model::Plan::example(date());
        plan.accounts.truncate(2);
        plan.accounts[0].balance = 10_000.;
        plan.accounts[0].balance_as_of = "2026-12-01".into();
        plan.accounts[0].contributions[0].timing = crate::model::Timing::OneTime {
            on: "2026-12-10".into(),
        };
        app.update(cx, |app, cx| {
            app.plan = plan;
            app.select(None, cx);
        });
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("Workplace 401(k), As of 2026-12-01, $10,000"));
        assert!(tree.contains("Roth IRA, Roth, $22,100"));
        assert!(!tree.contains("Estimated, $"));
    });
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
    let report = AccountReport {
        available: remotes.to_vec(),
        ..Default::default()
    };
    assert_eq!(plan.refresh(&report), 0);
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
    assert_eq!(
        rule.description(Amounts::Shown),
        "Monthly · 5% of annual salary"
    );
    rule.salary_basis = Some(SalaryBasis::Monthly);
    assert_eq!(
        rule.description(Amounts::Shown),
        "Monthly · 5% of monthly pay"
    );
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
    let fetched = |balance| {
        let mut report = snapshot(balance);
        report.available[0].received_at = "2026-12-10T12:00:00Z".into();
        report
    };
    cx.update(|window, cx| {
        app.update(cx, |app, cx| {
            app.plan = crate::model::Plan::example(date());
            app.browse(cx);
            app.received(fetched(10_500.), cx);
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
        app.update(cx, |app, cx| app.received(fetched(10_510.), cx));
        assert!(!app.read(cx).current().unwrap().balance_includes_deposits);
        app.update(cx, |app, cx| app.received(snapshot(10_560.), cx));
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
        for _ in 0..7 {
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

#[test]
fn suggested_types_use_provider_details_and_whole_words_without_the_mask() {
    use retirement_core::scenario::AccountKind::{Other, Pretax, Roth, Taxable};
    let mut remote = snapshot(0.).available.remove(0);
    for (name, raw, kind) in [
        ("Workplace plan", Some("401(k)"), Pretax),
        ("Roth 401K", Some("401(k)"), Roth),
        ("Retirement", Some("ROTH_IRA"), Roth),
        ("403(b) plan", None, Pretax),
        ("Employer 457B", None, Pretax),
        ("Fidelity Rollover IRA", None, Pretax),
        ("Traditional IRA", Some("Brokerage"), Pretax),
        ("Individual brokerage", None, Taxable),
        ("Individual - TOD", None, Taxable),
        ("Individual", None, Taxable),
        ("Joint WROS", None, Taxable),
        ("Individual retirement account", None, Other),
        ("Individual 401(k)", None, Pretax),
        ("Savings", Some("Cash Management"), Taxable),
        ("HSA", Some("Brokerage"), Other),
        ("Growth fund ••••ROTH", None, Other),
        ("IRA", None, Other),
        ("Investment account", None, Other),
    ] {
        remote.name = name.into();
        remote.raw_type = raw.map(str::to_owned);
        let mut plan = crate::model::Plan::empty(date());
        plan.attach(&remote, None).unwrap();
        assert_eq!(plan.accounts[0].kind, kind, "{name}");
        assert_eq!(plan.accounts[0].name, name);
        assert_eq!(plan.accounts[0].balance, 0.);
        assert!(plan.accounts[0].contributions.is_empty());
        assert_eq!(plan.accounts[0].annual_rate, None);
    }
}

#[gpui_kit::test]
fn customize_reviews_the_snapshot_before_creating_one_link_and_one_rule(cx: &mut TestAppContext) {
    use retirement_core::scenario::{AccountKind, ContributionType, Placement};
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
        let mut report = snapshot(12_000.25);
        report.available[0].raw_type = Some("401(k)".into());
        app.update(cx, |app, cx| app.received(report, cx));
        window.render_frame(cx);
        assert!(window.find("review-accounts").visible());
        window.click("review-accounts", cx);
        window.click("customize-retirement", cx);
        assert_eq!(window.find("account-name").value(), Some("Workplace plan"));
        assert_eq!(window.find("account-balance").value(), Some("12000.25"));
        assert_eq!(window.find("account-as-of").value(), Some("2026-12-12"));
        assert!(window.try_find("preset-roth").is_none());
        window.input("250.50", cx);
        assert_eq!(window.find("account-monthly").value(), Some("250.50"));
        window.click("editor-cancel", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(app.read(cx).overlay.is_none());
        assert!(app.read(cx).plan.accounts.is_empty());
        window.click("customize-retirement", cx);
        assert_eq!(window.find("account-monthly").value(), Some(""));
        window.input("275.50", cx);
        window.click("account-roth", cx);
        window.click("account-name", cx);
        window.press("cmd-a", cx);
        window.input("Work savings", cx);
        window.click("account-rate", cx);
        window.input("5.5", cx);
        window.click("editor-save", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("forecast-total").visible());
        assert!(window.try_find("review-accounts").is_none());
        let account = app.read(cx).current().unwrap();
        assert_eq!(account.kind, AccountKind::Roth);
        assert_eq!(account.name, "Work savings");
        assert_eq!(account.balance, 12_000.25);
        assert_eq!(account.annual_rate, Some(0.055));
        assert!(account.balance_includes_deposits);
        assert_eq!(account.remote_id(), Some("retirement"));
        let [rule] = account.contributions.as_slice() else {
            panic!("expected one monthly deposit")
        };
        assert_eq!(rule.amount, 275.50);
        assert_eq!(rule.start_date, Some(date().to_string()));
        assert_eq!(rule.contribution_type, ContributionType::Flat);
        assert_eq!(
            rule.timing,
            crate::model::Timing::Monthly {
                day: None,
                placement: Some(Placement::End)
            }
        );
        assert!(rule.enabled);
        let original = account.clone();
        app.update(cx, |app, cx| app.received(snapshot(13_000.), cx));
        assert_eq!(
            app.read(cx).current().unwrap(),
            &crate::model::Account {
                balance: 13_000.,
                ..original
            }
        );
        window.click("fidelity", cx);
        window.render_frame(cx);
        assert!(window.try_find("customize-retirement").is_none());
        assert!(window.find("view-retirement").visible());
    });
}

#[gpui_kit::test]
fn batch_import_skips_linked_accounts_and_requires_resolving_duplicates(cx: &mut TestAppContext) {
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
        let mut report = snapshot(100.);
        let mut second = snapshot(0.).available.remove(0);
        second.id = "second".into();
        report.available.push(second);
        app.update(cx, |app, cx| {
            app.browse(cx);
            app.received(report.clone(), cx);
            assert_eq!(app.batch_size(), None);
            app.add_all(cx);
            assert!(app.plan.accounts.is_empty());
            report.available[1].fingerprint = None;
            app.received(report.clone(), cx);
            assert_eq!(app.batch_size(), None);
            report.available[1].fingerprint = Some("second".into());
            app.plan = crate::model::Plan::example(date());
            app.received(report.clone(), cx);
            assert_eq!(app.batch_size(), None);
            app.plan = crate::model::Plan::empty(date());
            let mut linked = snapshot(50.).available.remove(0);
            linked.id = "previous".into();
            linked.fingerprint = None;
            app.plan.attach(&linked, None).unwrap();
            assert_eq!(app.batch_size(), None);
            linked.fingerprint = Some("previous".into());
            report.available.push(linked);
            report.unavailable.push(UnavailableAccount {
                fingerprint: None,
                id: "unavailable".into(),
                connection: connection(1),
                name: "Old plan".into(),
                institution: "Fidelity".into(),
                reason: retirement_sync::Error::InvalidBalance,
            });
            app.received(report, cx);
            assert_eq!(app.batch_size(), Some(2));
        });
        window.render_frame(cx);
        let bounds = window.find("import-all").bounds();
        assert!(bounds.right() <= px(1000.));
        window.click("import-all", cx);
        window.render_frame(cx);
        assert!(window.find("forecast-total").visible());
        assert!(app.read(cx).selected.is_none());
        assert_eq!(app.read(cx).plan.accounts.len(), 3);
        assert_eq!(app.read(cx).suggestions().count(), 0);
        window.click("fidelity", cx);
        window.render_frame(cx);
        assert!(window.try_find("import-all").is_none());
        app.update(cx, Planner::add_all);
        assert_eq!(app.read(cx).plan.accounts.len(), 3);
    });
}

#[gpui_kit::test]
fn an_updated_balance_keeps_the_pending_import_edits(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.update(|window, cx| {
        app.update(cx, |app, cx| {
            app.browse(cx);
            app.received(snapshot(100.), cx);
        });
        window.render_frame(cx);
        window.click("customize-retirement", cx);
        window.input("250", cx);
        app.update(cx, |app, cx| app.received(snapshot(200.), cx));
        window.click("editor-save", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        let account = app.read(cx).current().unwrap();
        assert_eq!(account.balance, 200.);
        assert_eq!(account.contributions[0].amount, 250.);
        assert!(window.find("forecast-total").visible());
    });
}

#[gpui_kit::test]
fn individual_imports_stay_on_fidelity_until_the_last_suggestion(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (app, cx) = cx.add_window_view(|window, cx| Planner::new(date(), window, cx));
    app.update(cx, |app, cx| {
        let mut report = snapshot(500.);
        let mut second = snapshot(700.).available.remove(0);
        second.id = "second".into();
        second.fingerprint = Some("second".into());
        report.available.push(second);
        app.browse(cx);
        app.received(report, cx);
        app.attach("retirement", None, cx);
        assert!(app.show_connections);
        assert_eq!(app.suggestions().count(), 1);
        assert_eq!(app.batch_size(), None);
        app.attach("second", None, cx);
        assert!(!app.show_connections);
        assert_eq!(app.current().unwrap().balance, 700.);
    });
}

#[gpui_kit::test]
fn only_index_and_mosaic_shortcuts_switch_the_active_plan(cx: &mut TestAppContext) {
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
        window.click("example", cx);
        let plan = app.read(cx).plan.clone();
        let forecast = app.read(cx).forecast.clone();
        window.click("chart-growth", cx);
        assert!(window.try_find("forecast-allocation").is_none());
        for key in [
            "cmd-2", "cmd-1", "cmd-3", "cmd-4", "cmd-5", "cmd-6", "cmd-0",
        ] {
            window.press(key, cx);
            window.render_frame(cx);
            assert_eq!(
                window.try_find("forecast-allocation").is_some(),
                key != "cmd-0"
            );
            assert!(
                window
                    .find("forecast-total")
                    .label()
                    .unwrap()
                    .contains("$1,970,223")
            );
            assert_eq!(window.find("chart-growth").selected(), Some(true));
        }
        assert_eq!(app.read(cx).forecast, forecast);
        assert_eq!(app.read(cx).plan, plan);
        let id = plan.accounts[0].id.clone();
        window.click(gpui_kit::SharedString::from(format!("select-{id}")), cx);
        window.press("cmd-2", cx);
        window.render_frame(cx);
        assert!(window.find("forecast-allocation").visible());
        assert_eq!(app.read(cx).selected.as_ref(), Some(&id));
        window.click("add-rule", cx);
        window.press("cmd-0", cx);
        assert!(window.find("plan-editor").visible());
        window.press("escape", cx);
        window.click("portfolio", cx);
        assert!(window.find("forecast-allocation").visible());
    });
}

#[gpui_kit::test]
fn obfuscate_mode_hides_every_amount_until_switched_off(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let mut app = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        app = Some(planner.clone());
        Root::new(planner, window, cx)
    });
    let app = app.unwrap();
    cx.simulate_resize(size(px(1240.), px(2400.)));
    cx.simulate_accessibility_activation();
    let tree = |window: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    };
    let discloses = |tree: &str| {
        ["84500", "22100"].iter().any(|raw| tree.contains(raw))
            || tree
                .split('$')
                .skip(1)
                .any(|rest| rest.starts_with(|ch: char| ch.is_ascii_digit()))
    };
    cx.update(|window, cx| {
        app.update(cx, |app, cx| {
            app.plan = crate::model::Plan::example(date());
            app.received(snapshot(10_500.), cx);
            app.select(None, cx);
        });
        assert!(discloses(&tree(window, cx)));
        window.click("settings", cx);
        window.render_frame(cx);
        assert_eq!(window.find("obfuscate").checked(), Some(false));
        window.click("obfuscate", cx);
        window.render_frame(cx);
        assert_eq!(window.find("obfuscate").checked(), Some(true));
        window.click("settings-done", cx);

        let portfolio = tree(window, cx);
        assert!(portfolio.contains("Workplace 401(k), starting balance $••••••"));
        assert!(!discloses(&portfolio));
        for id in [
            "chart-growth",
            "chart-range",
            "forecast-year-2027",
            "forecast-month-2027-01",
        ] {
            window.click(id, cx);
            assert!(!discloses(&tree(window, cx)), "{id}");
        }
    });
    let first = cx.read(|cx| app.read(cx).plan.accounts[0].clone());
    for id in [
        "assumptions".to_owned(),
        "edit-account".to_owned(),
        format!("edit-{}", first.contributions[0].id),
    ] {
        cx.update(|window, cx| {
            app.update(cx, |app, cx| app.select(Some(first.id.clone()), cx));
            assert!(!discloses(&tree(window, cx)), "account");
            window.click(gpui_kit::SharedString::from(id.clone()), cx);
            assert!(!discloses(&tree(window, cx)), "{id}");
            assert!(window.find("plan-editor").visible(), "{id}");
            window.click("editor-cancel", cx);
        });
    }
    cx.update(|window, cx| {
        app.update(cx, Planner::browse);
        assert!(!discloses(&tree(window, cx)), "fidelity");
        window.click("map-retirement", cx);
        assert!(!discloses(&tree(window, cx)), "link choices");
        window.click(
            gpui_kit::SharedString::from(format!("link-retirement-{}", first.id)),
            cx,
        );
        let prompt = tree(window, cx);
        assert!(prompt.contains("Replace Workplace 401(k) ($•••••• on"));
        assert!(!discloses(&prompt));
        window.click("cancel", cx);

        window.render_frame(cx);
        window.click("settings", cx);
        window.render_frame(cx);
        window.click("obfuscate", cx);
        window.press("escape", cx);
        assert!(discloses(&tree(window, cx)));
        assert_eq!(app.read(cx).plan.accounts[0], first);
    });
}

#[gpui_kit::test]
fn settings_shortcut_waits_for_an_open_editor_and_restores_focus(cx: &mut TestAppContext) {
    cx.update(crate::design::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let planner = cx.new(|cx| Planner::new(date(), window, cx));
        Root::new(planner, window, cx)
    });
    cx.simulate_resize(size(px(1000.), px(650.)));
    cx.update(|window, cx| {
        window.render_frame(cx);
        for _ in 0..7 {
            window.press("tab", cx);
            if window.find("welcome-manual").focused() == Some(true) {
                break;
            }
        }
        window.press("enter", cx);
        assert!(window.find("plan-editor").visible());
    });
    cx.simulate_keystrokes("cmd-,");
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("settings-panel").is_none());
        window.press("escape", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("welcome-manual").focused(), Some(true));
    });
    cx.simulate_keystrokes("cmd-,");
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("settings-panel").visible());
        window.press("escape", cx);
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("settings-panel").is_none());
        assert_eq!(window.find("welcome-manual").focused(), Some(true));
    });
}
