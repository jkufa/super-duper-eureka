use gpui_kit::{
    App, Background, Div, canvas, checkerboard,
    component::{Theme, ThemeMode},
    div, fill, pattern_slash,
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
pub const SERIES: [u32; 10] = [
    0x1861e6, 0x202c45, 0x84b4ff, 0x677897, 0x394ba4, 0x80c9e2, 0x444444, 0x446c98, 0xa2aaba,
    0x224b75,
];

pub mod figures;
pub mod mosaic;
pub const SIGNAL: u32 = 0xff460c;
pub const ULTRAMARINE: u32 = 0x1022ce;
pub const VERMILION: u32 = 0xff480d;

const TYPE: [u32; 10] = [
    INK, 0xb5b5b5, SIGNAL, 0x606060, 0xffad8c, 0x838383, 0x444444, 0xa93310, 0xdadada, 0x73301b,
];
const CONTOUR: [u32; 10] = [
    ULTRAMARINE,
    0x141526,
    0x97b3ff,
    0x677897,
    0x394ba4,
    0x80c9e2,
    0x444444,
    0x446c98,
    0xa2aaba,
    0x224b75,
];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Studio {
    #[default]
    Index,
    Contour,
    Mosaic,
    Type,
    Timeline,
    Cadence,
    Assembly,
}

#[derive(Clone, Debug, PartialEq, gpui_kit::Action)]
#[action(namespace = planner, no_json)]
pub struct ChooseDesign(pub Studio);

impl Studio {
    pub const ALL: [Self; 7] = [
        Self::Index,
        Self::Contour,
        Self::Mosaic,
        Self::Type,
        Self::Timeline,
        Self::Cadence,
        Self::Assembly,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Index => "Index",
            Self::Contour => "Contour",
            Self::Mosaic => "Mosaic",
            Self::Type => "Type",
            Self::Timeline => "Timeline",
            Self::Cadence => "Cadence",
            Self::Assembly => "Assembly",
        }
    }

    pub fn adjacent(self, delta: isize) -> Self {
        let index = Self::ALL
            .iter()
            .position(|&s| s == self)
            .unwrap_or_default();
        Self::ALL[(index as isize + delta).rem_euclid(Self::ALL.len() as isize) as usize]
    }

    pub fn color(self, index: usize) -> u32 {
        let colors = match self {
            Self::Type => &TYPE,
            Self::Contour => &CONTOUR,
            Self::Mosaic => &mosaic::SERIES,
            _ => &SERIES,
        };
        colors[index % colors.len()]
    }

    pub fn swatch(self, color: u32, print: Print) -> Div {
        match self {
            Self::Mosaic => mosaic::swatch(color, 14.),
            Self::Cadence => print.swatch(),
            _ => div().flex_none().size(px(9.)).bg(rgb(color)),
        }
    }
}

pub fn compact(window: &gpui_kit::Window) -> bool {
    window.viewport_size().width < px(1120.) || window.viewport_size().height < px(740.)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Print {
    Slash,
    Solid,
    Hatch,
    Check,
    Reverse,
    Fine,
    Group,
}

impl Print {
    pub fn accounts(included: impl Iterator<Item = bool>) -> impl Iterator<Item = Self> {
        let prints = [
            Self::Slash,
            Self::Solid,
            Self::Hatch,
            Self::Check,
            Self::Reverse,
            Self::Fine,
        ];
        let mut used = [false; 6];
        included.enumerate().map(move |(index, included)| {
            let slot = index % prints.len();
            if !included {
                return prints[slot];
            }
            let slot = if used[slot] {
                used.iter().position(|&taken| !taken).unwrap_or(slot)
            } else {
                slot
            };
            used[slot] = true;
            prints[slot]
        })
    }

    pub fn ink(self) -> u32 {
        match self {
            Self::Slash | Self::Check | Self::Fine => VERMILION,
            Self::Solid | Self::Hatch | Self::Reverse | Self::Group => INK,
        }
    }

    pub fn passes(self, scale: f32) -> impl Iterator<Item = Background> {
        let slash =
            |color, width: f32, gap: f32| pattern_slash(rgb(color), width * scale, gap * scale);
        let (base, pattern) = match self {
            Self::Slash => (VERMILION, Some(slash(PAPER, 3.75, 16.25))),
            Self::Solid => (INK, None),
            Self::Hatch => (PAPER, Some(slash(INK, 1.5, 3.5))),
            Self::Check => (PAPER, Some(checkerboard(rgb(VERMILION), 4. * scale))),
            Self::Reverse => (INK, Some(slash(PAPER, 1.5, 6.5))),
            Self::Fine => (PAPER, Some(slash(VERMILION, 1., 2.))),
            Self::Group => (PAPER, Some(checkerboard(rgb(INK), 2. * scale))),
        };
        std::iter::once(rgb(base).into())
            .chain(pattern)
            .chain((self == Self::Slash).then(|| slash(PAPER, 2.25, 20.)))
    }

    pub fn swatch(self) -> Div {
        div().flex_none().w(px(18.)).h(px(12.)).child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let size = if self == Self::Slash { 0.38 } else { 0.7 };
                    for pass in self.passes(window.scale_factor() * size) {
                        window.paint_quad(fill(bounds, pass));
                    }
                },
            )
            .size_full(),
        )
    }
}

pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    cx.bind_keys(
        Studio::ALL
            .into_iter()
            .zip([
                "cmd-0", "cmd-1", "cmd-2", "cmd-3", "cmd-4", "cmd-5", "cmd-6",
            ])
            .map(|(studio, key)| gpui_kit::KeyBinding::new(key, ChooseDesign(studio), None)),
    );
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

    #[test]
    fn six_visible_accounts_keep_distinct_patterns_across_exclusions() {
        let included = [true, false, true, true, true, true, true];
        let marks: Vec<_> = Print::accounts(included.into_iter()).collect();
        assert_eq!(marks[0], Print::Slash);
        assert_eq!(marks[2], Print::Hatch);
        assert_eq!(marks[6], Print::Solid);
        for (i, mark) in marks.iter().enumerate().filter(|(i, _)| included[*i]) {
            assert_ne!(*mark, Print::Group);
            assert!(
                !marks[..i]
                    .iter()
                    .enumerate()
                    .any(|(j, previous)| included[j] && previous == mark)
            );
        }
    }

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
