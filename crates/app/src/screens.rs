use crate::{design::Studio, planner::Planner};
use gpui_kit::{AppContext, base::Root, px, size, test::TestWindowExt};
use retirement_core::date::CalendarDate;
use retirement_sync::{AccountReport, RemoteAccount};

fn date() -> CalendarDate {
    CalendarDate::new(2026, 12, 13).unwrap_or_else(crate::planner::today)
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
        Planner::bind_designs(&planner, cx);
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
    if std::env::args().any(|arg| arg == "--designs") {
        let output = output.join("designs");
        std::fs::create_dir_all(&output)?;
        for screen in ["welcome", "portfolio"] {
            if screen == "portfolio" {
                cx.update_window(handle.into(), |_, window, cx| window.click("example", cx))?;
            }
            for studio in Studio::ALL {
                cx.update_window(handle.into(), |_, window, cx| {
                    window.render_frame(cx);
                    if screen == "portfolio" {
                        window.hover("forecast-total", cx);
                    }
                })?;
                cx.run_until_parked();
                cx.capture_screenshot(handle.into())?
                    .save(output.join(format!("{}-{screen}.png", studio.name())))?;
                cx.update_window(handle.into(), |_, window, cx| {
                    window.click("next-design", cx)
                })?;
                cx.run_until_parked();
            }
        }
        cx.update_window(handle.into(), |_, window, cx| {
            window.click("design-picker", cx)
        })?;
        cx.run_until_parked();
        cx.capture_screenshot(handle.into())?
            .save(output.join("picker.png"))?;
        return Ok(());
    }
    for (screen, button) in [
        ("welcome", None),
        ("portfolio", Some("example")),
        ("hover", None),
        ("assumptions", Some("assumptions")),
        ("account", Some("editor-cancel")),
        ("rule", Some("add-rule")),
        ("fidelity", Some("editor-cancel")),
        ("import", None),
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
                "import" => app.update(cx, |p, cx| p.received(snapshot(88_123.45), cx)),
                _ => {}
            }
            window.render_frame(cx);
            match screen {
                "portfolio" => window.hover("forecast-total", cx),
                "hover" => window.hover("forecast-plot", cx),
                _ => {}
            }
        })?;
        cx.run_until_parked();
        cx.capture_screenshot(handle.into())?
            .save(output.join(format!("{screen}.png")))?;
    }
    Ok(())
}
