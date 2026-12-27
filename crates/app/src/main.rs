extern crate gpui_kit as gpui;

mod amounts;
mod connections;
mod design;
mod editor;
mod forecast;
mod model;
mod planner;
#[cfg(feature = "screens")]
mod screens;
mod store;
#[cfg(feature = "screens")]
mod studies;
mod view;

use gpui_kit::{
    App, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, WindowBounds, WindowOptions,
    prelude::*, px, size,
};

use design::{ChooseDesign, Design};
use planner::{OpenSettings, Planner};

gpui_kit::actions!(planner, [Quit]);

fn main() -> gpui_kit::Result<()> {
    #[cfg(feature = "screens")]
    if std::env::args().any(|arg| arg == "--screens") {
        if std::env::args().any(|arg| arg == "--mosaic") {
            return studies::run();
        }
        return screens::run();
    }
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            crate::design::init(cx);
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-w", Quit, None),
            ]);
            cx.set_menus([
                Menu::new("Retirement Planner").items([
                    MenuItem::action("Settings…", OpenSettings),
                    MenuItem::separator(),
                    MenuItem::action("Quit Retirement Planner", Quit),
                ]),
                Menu::new("Design").items(
                    Design::ALL.map(|design| MenuItem::action(design.name(), ChooseDesign(design))),
                ),
            ]);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let bounds = Bounds::centered(None, size(px(1240.), px(840.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(1000.), px(650.))),
                titlebar: Some(TitlebarOptions {
                    title: Some(
                        if cfg!(feature = "mosaic-preview") {
                            "Mosaic preview · Changes are temporary · Fidelity offline"
                        } else {
                            "Retirement Planner"
                        }
                        .into(),
                    ),
                    ..Default::default()
                }),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, move |window, cx| {
                let planner = cx.new(|cx| {
                    #[cfg(feature = "screens")]
                    if cfg!(feature = "mosaic-preview") {
                        return studies::preview(window, cx);
                    }
                    let stored = store::Store::open().and_then(|store| {
                        let plan = store.read(planner::today())?;
                        Ok((store, plan))
                    });
                    Planner::start(stored, window, cx)
                });

                let quit = planner.downgrade();
                cx.on_action(move |_: &Quit, cx: &mut App| {
                    if quit.update(cx, Planner::can_quit).unwrap_or(true) {
                        cx.quit();
                    }
                });
                let close = planner.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    close.update(cx, Planner::can_quit).unwrap_or(true)
                });
                planner
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    Ok(())
}

#[cfg(test)]
mod tests;
