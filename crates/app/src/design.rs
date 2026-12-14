use gpui_kit::{
    App,
    component::{Theme, ThemeMode},
    px, rgb,
};

pub const INK: u32 = 0x171717;
pub const MUTED: u32 = 0x646464;
pub const LINE: u32 = 0xdedede;
pub const ACCENT: u32 = 0x171717;
pub const ON_ACCENT: u32 = 0xffffff;
pub const HOVER: u32 = 0x333333;
pub const PRESSED: u32 = 0x454545;
pub const CANVAS: u32 = 0xfafafa;
pub const PAPER: u32 = 0xffffff;
pub const PALE: u32 = 0xf5f5f5;
pub const SELECTED: u32 = 0xeaeaea;
pub const FOCUS: u32 = 0xdbeafe;
pub const RING: u32 = 0x1762d7;
pub const LOSS: u32 = 0xb42328;
pub const WARN: u32 = 0x904a08;
pub const WARNING_BG: u32 = 0xfff5e5;
pub const SERIES: [u32; 10] = [
    0x262626, 0x3974d8, 0x93b6f6, 0x008a75, 0xa04b85, 0xb46b23, 0x64748b, 0x557b46, 0x6750ad,
    0xcb7541,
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
        theme.colors.primary = rgb(ACCENT).into();
        theme.colors.primary_foreground = rgb(ON_ACCENT).into();
        theme.colors.primary_hover = rgb(HOVER).into();
        theme.colors.primary_active = rgb(PRESSED).into();
        theme.colors.input = rgb(LINE).into();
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
