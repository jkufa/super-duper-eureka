use gpui_kit::{
    App,
    component::{Theme, ThemeMode},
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

pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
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
