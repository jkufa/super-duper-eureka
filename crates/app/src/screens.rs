use crate::planner::Planner;
use gpui_kit::{AppContext, base::Root, px, size, test::TestWindowExt};
use retirement_core::date::CalendarDate;
use retirement_sync::{AccountReport, RemoteAccount};

fn date() -> CalendarDate {
    CalendarDate::new(2026, 12, 13).unwrap_or_else(crate::planner::today)
}

fn snapshot(balance: f64) -> AccountReport {
    let login = serde_json::from_value("00000000-0000-4000-8000-000000000001".into())
        .unwrap_or_else(|_| unreachable!("Example login ID isn't a UUID"));
    AccountReport {
        available: vec![RemoteAccount {
            raw_type: Some("401(k)".into()),
            fingerprint: Some("demo".into()),
            id: "retirement".into(),
            connection: login,
            name: "Workplace plan".into(),
            institution: "Fidelity".into(),
            balance,
            as_of: "2026-12-12".into(),
            received_at: "2026-12-12T17:00:00Z".into(),
        }],
        unavailable: vec![],
        logins: [login].into(),
        repairs: vec![],
    }
}

pub fn run() -> gpui_kit::Result<()> {
    use gpui_kit::{HeadlessAppContext, assets::Assets, platform};
    let mut cx = HeadlessAppContext::with_platform(
        platform::current_platform(true).text_system(),
        std::sync::Arc::new(Assets),
        platform::current_headless_renderer,
    );
    cx.update(|cx| {
        crate::design::init(cx);
        cx.set_reduce_motion(true);
    });
    let mut app = None;
    let compact = std::env::args().any(|arg| arg == "--compact");
    let dimensions = if compact {
        size(px(1000.), px(650.))
    } else {
        size(px(1240.), px(840.))
    };
    let handle = cx.open_window(dimensions, |w, cx| {
        let planner = cx.new(|cx| Planner::new(date(), w, cx));
        app = Some(planner.clone());
        cx.new(|cx| Root::new(planner, w, cx))
    })?;
    let app = app.ok_or_else(|| std::io::Error::other("Window did not open"))?;
    let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/screens");
    let output = if compact {
        output.join("compact")
    } else {
        output
    };
    std::fs::create_dir_all(&output)?;
    for (screen, button) in [
        ("welcome", None),
        ("portfolio", Some("example")),
        ("hover", None),
        ("assumptions", Some("assumptions")),
        ("account", Some("editor-cancel")),
        ("rule", Some("add-rule")),
        ("paycheck", Some("rule-salary")),
        ("fidelity", Some("editor-cancel")),
        ("import", None),
        ("customize", Some("customize-retirement")),
        ("manual", Some("editor-cancel")),
        ("settings", Some("editor-cancel")),
        ("obfuscated", Some("obfuscate")),
        ("obfuscated-mosaic", None),
        ("obfuscated-account", None),
        ("obfuscated-editor", Some("edit-account")),
    ] {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            if let Some(button) = button {
                window.click(button, cx);
            }
        })?;
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            match screen {
                "account" => app.update(cx, |p, cx| {
                    p.select(Some(p.plan.accounts[0].id.clone()), cx)
                }),
                "fidelity" => app.update(cx, |p, cx| {
                    p.demo(cx);
                    p.browse(cx);
                }),
                "import" => app.update(cx, |p, cx| {
                    let mut report = snapshot(88_123.45);
                    report.available.push(RemoteAccount {
                        id: "ira".into(),
                        name: "Roth IRA".into(),
                        raw_type: None,
                        fingerprint: Some("demo-ira".into()),
                        ..snapshot(21_320.).available.remove(0)
                    });
                    p.received(report, cx);
                }),
                "paycheck" => {
                    window.input("12", cx);
                    window.render_frame(cx);
                    window.click("rule-biweekly", cx);
                }
                "manual" => window.click("add-account", cx),
                "settings" => {
                    app.update(cx, Planner::demo);
                    window.render_frame(cx);
                    window.click("settings", cx);
                }
                "obfuscated" => window.click("settings-done", cx),
                "obfuscated-mosaic" => app.update(cx, |p, cx| {
                    p.choose_design(crate::design::Design::Mosaic, cx)
                }),
                "obfuscated-account" => app.update(cx, |p, cx| {
                    p.select(Some(p.plan.accounts[1].id.clone()), cx)
                }),
                _ => {}
            }
            window.render_frame(cx);
            match screen {
                "portfolio" => window.hover("forecast-total", cx),
                "hover" | "obfuscated" | "obfuscated-mosaic" => window.hover("forecast-plot", cx),
                _ => {}
            }
        })?;
        cx.run_until_parked();
        cx.capture_screenshot(handle.into())?
            .save(output.join(format!("{screen}.png")))?;
    }
    Ok(())
}
