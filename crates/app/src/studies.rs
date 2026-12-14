use std::{path::Path, sync::Arc};

use gpui_kit::{
    AppContext, HeadlessAppContext, assets::Assets, base::Root, platform, px, size,
    test::TestWindowExt,
};
use retirement_core::date::CalendarDate;

use crate::{design::Studio, model::Plan, planner::Planner};

#[derive(Clone, Copy, Debug)]
enum Screen {
    Welcome,
    Portfolio,
    Highlight,
    Growth,
    Range,
    Account,
    Rule,
    Crowded,
    Zero,
    Fidelity,
    Error,
}

fn example(date: CalendarDate) -> Plan {
    let mut plan = Plan::example(date);
    for (account, id) in plan.accounts.iter_mut().zip([
        "cf862422-3d95-47f6-b93d-04876b43859b",
        "a7d2407c-e714-4167-9874-3751606e52f3",
        "d163ea10-037b-4995-98be-e55df1fd34bf",
    ]) {
        account.id = id.into();
        for (i, rule) in account.contributions.iter_mut().enumerate() {
            rule.id = format!("deposit-{id}-{i}");
        }
    }
    plan
}

fn crowded(date: CalendarDate) -> Plan {
    let mut plan = example(date);
    for (i, (name, balance)) in [
        ("Employee stock purchase plan • 42", 41_500.),
        ("Employee stock purchase plan • 47", 41_500.),
        ("Rollover IRA", 4_000.),
        ("HSA", 0.01),
        ("After-tax savings", 0.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut account = plan.accounts[2].clone();
        account.id = format!("c02c90ab-99cb-4021-b116-44980b11d5{i:02}");
        account.name = name.into();
        account.balance = balance;
        account.contributions.clear();
        plan.accounts.push(account);
    }
    plan
}

fn study_date() -> CalendarDate {
    CalendarDate::new(2026, 12, 13).unwrap_or_else(crate::planner::today)
}

pub fn preview(window: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<Planner>) -> Planner {
    let date = study_date();
    let mut planner = Planner::new(date, window, cx);
    planner.choose_design(Studio::Mosaic, cx);
    planner.original = Some(std::mem::replace(&mut planner.plan, example(date)));
    planner.select(None, cx);
    planner
}

pub fn run() -> gpui_kit::Result<()> {
    let mut cx = HeadlessAppContext::with_platform(
        platform::current_platform(true).text_system(),
        Arc::new(Assets),
        platform::current_headless_renderer,
    );
    cx.update(|cx| {
        crate::design::init(cx);
        cx.set_reduce_motion(true);
    });
    let date = study_date();
    let compact = std::env::args().any(|arg| arg == "--compact");
    let (width, height, folder) = if compact {
        (1000., 650., "compact")
    } else {
        (1240., 840., "wide")
    };
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/mosaic-review")
        .join(folder);
    std::fs::create_dir_all(&output)?;
    let mut app = None;
    let handle = cx
        .open_window(size(px(width), px(height)), |window, cx| {
            let planner = cx.new(|cx| Planner::new(date, window, cx));
            Planner::bind_designs(&planner, cx);
            planner.update(cx, |p, cx| p.choose_design(Studio::Mosaic, cx));
            app = Some(planner.clone());
            cx.new(|cx| Root::new(planner, window, cx))
        })?
        .into();
    let app = app.ok_or_else(|| std::io::Error::other("Review window did not open"))?;
    for (screen, click) in [
        (Screen::Welcome, None),
        (Screen::Portfolio, Some("example")),
        (Screen::Highlight, None),
        (Screen::Growth, Some("chart-growth")),
        (Screen::Range, Some("chart-range")),
        (Screen::Account, None),
        (Screen::Rule, Some("add-rule")),
        (Screen::Crowded, Some("editor-cancel")),
        (Screen::Zero, None),
        (Screen::Fidelity, Some("exit-example")),
        (Screen::Error, Some("save-key")),
    ] {
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            if let Some(id) = click {
                window.click(id, cx);
            }
        })?;
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            app.update(cx, |p, cx| match screen {
                Screen::Portfolio => {
                    p.plan = example(date);
                    p.select(None, cx);
                }
                Screen::Account => p.select(Some(p.plan.accounts[0].id.clone()), cx),
                Screen::Crowded => {
                    p.plan = crowded(date);
                    p.select(None, cx);
                }
                Screen::Zero => {
                    p.plan = example(date);
                    for a in &mut p.plan.accounts {
                        a.balance = 0.;
                        a.contributions.clear();
                    }
                    p.select(None, cx);
                }
                Screen::Fidelity => p.browse(cx),
                _ => {}
            });
            window.render_frame(cx);
            match screen {
                Screen::Portfolio
                | Screen::Growth
                | Screen::Range
                | Screen::Crowded
                | Screen::Zero => window.hover("forecast-total", cx),
                Screen::Highlight => window.hover("forecast-allocation", cx),
                _ => {}
            }
        })?;
        cx.run_until_parked();
        cx.capture_screenshot(handle)?
            .save(output.join(format!("{screen:?}.png").to_lowercase()))?;
    }
    Ok(())
}

#[cfg(all(test, feature = "mosaic-preview"))]
#[gpui_kit::test]
fn preview_opens_the_fixed_example_and_exits_to_an_empty_plan(cx: &mut gpui_kit::TestAppContext) {
    cx.update(crate::design::init);
    let mut planner = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let app = cx.new(|cx| preview(window, cx));
        Planner::bind_designs(&app, cx);
        planner = Some(app.clone());
        Root::new(app, window, cx)
    });
    let planner = planner.unwrap();
    cx.update(|window, cx| {
        window.render_frame(cx);
        let app = planner.read(cx);
        assert_eq!(app.studio, Studio::Mosaic);
        assert_eq!(
            app.plan.accounts[0].id,
            example(study_date()).accounts[0].id
        );
        assert!(app.connections.request.is_none());
        assert!(window.find("forecast-total").visible());
        window.click("exit-example", cx);
        assert!(planner.read(cx).plan.accounts.is_empty());
        assert!(planner.read(cx).connections.request.is_none());
    });
}
