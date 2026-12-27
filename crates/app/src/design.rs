pub mod mosaic;

use gpui_kit::{
    App, Div, KeyBinding,
    component::{Theme, ThemeMode},
    div,
    prelude::*,
    px, rgb,
};

pub const INK: u32 = 0x101010;
pub const MUTED: u32 = 0x646464;
pub const LINE: u32 = 0xe3e3e3;
pub const ACCENT: u32 = 0x000000;
pub const ON_ACCENT: u32 = 0xffffff;
pub const HOVER: u32 = 0x333333;
pub const PRESSED: u32 = 0x454545;
pub const CANVAS: u32 = 0xfafafa;
pub const PAPER: u32 = 0xffffff;
pub const PALE: u32 = 0xf5f5f5;
pub const SELECTED: u32 = 0xf0f0f0;
pub const FOCUS: u32 = 0xdbeafe;
pub const RING: u32 = 0x505050;
pub const LOSS: u32 = 0xb42328;
pub const WARN: u32 = 0x904a08;
pub const WARNING_BG: u32 = 0xfff5e5;
const COBALT: u32 = 0x2631ee;
const VERMILION: u32 = 0xff4218;
const GREEN: u32 = 0x00865c;
const MOSAIC: [u32; 10] = [
    COBALT, VERMILION, GREEN, 0xb23ad9, 0xffac00, 0x174664, 0xd40061, 0x0083ad, 0x795040, 0x696bc3,
];

const INDEX: [u32; 10] = [
    0x1861e6, 0x202c45, 0x84b4ff, 0x677897, 0x394ba4, 0x80c9e2, 0x444444, 0x446c98, 0xa2aaba,
    0x224b75,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Design {
    Index,
    Mosaic,
}

#[derive(Clone, Debug, PartialEq, gpui_kit::Action)]
#[action(namespace = planner, no_json)]
pub struct ChooseDesign(pub Design);

impl Design {
    pub const ALL: [Self; 2] = [Self::Index, Self::Mosaic];

    pub fn name(self) -> &'static str {
        match self {
            Self::Index => "Index",
            Self::Mosaic => "Mosaic",
        }
    }

    fn shortcut(self) -> &'static str {
        match self {
            Self::Index => "cmd-0",
            Self::Mosaic => "cmd-2",
        }
    }

    pub fn color(self, index: usize) -> u32 {
        let palette = match self {
            Self::Index => &INDEX,
            Self::Mosaic => &MOSAIC,
        };
        palette[index % palette.len()]
    }

    pub fn swatch(self, color: u32) -> Div {
        match self {
            Self::Index => div().flex_none().size(px(9.)).bg(rgb(color)),
            Self::Mosaic => mosaic::swatch(color, 14.),
        }
    }
}

pub fn compact(window: &gpui_kit::Window) -> bool {
    window.viewport_size().width < px(1120.) || window.viewport_size().height < px(740.)
}

pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    cx.set_global(crate::amounts::Amounts::Shown);
    cx.bind_keys(
        Design::ALL.map(|design| KeyBinding::new(design.shortcut(), ChooseDesign(design), None)),
    );
    cx.bind_keys([KeyBinding::new("cmd-,", crate::planner::OpenSettings, None)]);
    Theme::change(ThemeMode::Light, None, cx);
    Theme::update(cx, |theme| {
        theme.radius = px(0.);
        theme.radius_lg = px(0.);
        theme.window_radius = px(0.);
        theme.shadow = false;
        theme.focus_ring = false;
        theme.colors.foreground = rgb(INK).into();
        theme.colors.background = rgb(PAPER).into();
        theme.colors.muted_foreground = rgb(MUTED).into();
        theme.colors.input = rgb(0xd4d4d4).into();
        theme.colors.primary = rgb(ACCENT).into();
        theme.colors.primary_foreground = rgb(ON_ACCENT).into();
        theme.colors.primary_hover = rgb(HOVER).into();
        theme.colors.primary_active = rgb(PRESSED).into();
        theme.colors.ring = rgb(RING).into();
        theme.colors.border = rgb(LINE).into();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::TestAppContext;

    #[gpui_kit::test]
    fn square_corners_reach_controls_and_scrollbars(cx: &mut TestAppContext) {
        cx.update(init);
        cx.update(|cx| {
            let theme = Theme::global(cx);
            let radius = theme.radius_tokens();
            for size in [
                radius.sm,
                radius.md,
                radius.lg,
                radius.xl,
                radius.full,
                theme.window_radius,
            ] {
                assert_eq!(size, px(0.));
            }
            assert_eq!(gpui_kit::base::Theme::global(cx).tokens.radius.md, px(0.));
        });
    }
}
