# Square corners for Retirement Planner

Baseline `284ec23` uses native Rust [GPUI Kit](https://gpui-kit.com/) and Component 0.13.0 with GPUI Pre 0.3.16. Keep the existing controls and chart. One app-local `design` module can own the palette, spacing, numeric type, shared surfaces and theme installation.

## Visual direction

- Put the projected balance first. Use a white canvas, a quiet secondary surface, ink actions and single 1 px dividers. Reserve color for focus, financial status and consistent account series. Follow [Geist’s color roles](https://vercel.com/geist/colors) for hover, pressed and selected states.
- Use 4/8/12/16/24 px spacing, 13–14 px system labels and a 32 px total. Right-align amounts and use tabular digits or Menlo for numeric columns. [Geist typography](https://vercel.com/geist/typography) pairs smaller mono labels with regular text.
- Share plain `Div` builders for panels, labels and square swatches. Use [Zed’s `RenderOnce`](https://gpui.rs/docs/concepts/views-elements/) for composed stateless controls. Keep stable IDs, focus handles and actions with their owners. [Longbridge](https://github.com/longbridge/gpui-kit/blob/24bbe05a8345e463355792e6d070f2269aec2e7a/docs/STYLING-AND-MOTION.md) recommends registering each interaction style once.

## Install once per app context

Use the same initializer in `main.rs`, `screens.rs` and UI test fixtures.

```rust
fn init(cx: &mut gpui_kit::App) {
    use gpui_kit::{component::{Theme, ThemeMode}, px};
    gpui_kit::init(cx);
    Theme::change(ThemeMode::Light, None, cx);
    Theme::update(cx, |t| {
        t.radius = px(0.);
        t.radius_lg = px(0.);
        t.window_radius = px(0.);
        t.focus_ring = false;
        t.shadow = false;
        t.colors.primary = gpui_kit::rgb(0x171717).into();
    });
}
```

[Theme::update](https://github.com/longbridge/gpui-kit/blob/24bbe05a8345e463355792e6d070f2269aec2e7a/crates/component/src/theme/mod.rs#L275-L308) synchronizes tokens and Base scrollbars. Set `primary_hover`, `primary_active`, `primary_foreground`, `border`, `input` and `ring` from the same palette. The theme covers default buttons, inputs, select popovers and rows, tooltips and [both switch parts](https://github.com/longbridge/gpui-kit/blob/24bbe05a8345e463355792e6d070f2269aec2e7a/crates/component/src/switch.rs#L217-L307). [Theme-level focus_ring](https://github.com/longbridge/gpui-kit/blob/24bbe05a8345e463355792e6d070f2269aec2e7a/crates/component/src/styled.rs#L271-L322) switches the rounded halo to a tinted border or line. Keep control focus enabled. Check borderless links separately. macOS owns native window chrome.

## App-specific geometry

The shared base removes all 19 baseline `.rounded(...)` and `.rounded_full()` calls in `view.rs`, `view/portfolio.rs`, `editor.rs`, `editor/controls.rs` and `forecast.rs`. This covers logo bars, account and legend swatches, welcome art, confirmation card, editor overlay and segments.

[AreaChart](https://github.com/longbridge/gpui-kit/blob/24bbe05a8345e463355792e6d070f2269aec2e7a/crates/component/src/chart/area_chart.rs#L536-L620) adds [circular dots and halos](https://github.com/longbridge/gpui-kit/blob/24bbe05a8345e463355792e6d070f2269aec2e7a/crates/component/src/plot/tooltip.rs#L241-L270) independently of `.tooltip_content()`. For strict zero radius, wrap `AreaChart<usize, SharedString, f64>` with `component::plot::Plot` and `PlotElement::new(self)`. Forward `id`, `accessibility_label`, `prepaint` (axis gutter), `paint` and `tooltip`. Keep `.appear(false)`. In `tooltip_state`, retain the crosshair and values.

```rust
let mut state = self.0.tooltip_state(position, bounds, cx)?;
state.dots.clear();
Some(state)
```

## Verify

Run `rg 'rounded|corner_radii|radius' crates/app/src`, `just test -p retirement-app` (includes `chart_modes_hover_and_layout_at_minimum_width`), `just screens` and `just check`. Inspect synthetic Metal captures at 1240×840. At 1000×650, tab through the editor, open a select, toggle switches, confirm deletion on example data and hover the chart. Static captures miss transient states.

## Implementation check

The app, Metal renderer and GPUI tests use the same initializer. The chart forwards its accessibility label, native plot layout, crosshair and hover value. Tests check both theme layers and the selected datum. The shared branch passed all 304 tests under `just check`, with the opt-in golden publisher skipped. The compact capture set includes focus, contribution controls and the hover crosshair. Both the 1240 × 840 default size and 1000 × 650 minimum were inspected using example data.

## Six native alternatives

Each alternative starts from the square base `375b5ff` and uses the same example data. Each passed its app tests, focused Clippy and formatting. The local gallery at `target/designs/comparison.html` includes 42 distinct Metal screenshots, seven per design. Render them again from a candidate with `just screens`. Keep the installed plan separate from visual testing.

| Design | Native commit | Principal change |
| --- | --- | --- |
| Index | `79c67d22` | White workspace, black actions, account amounts beside names |
| Slate | `9677f0ee` | Dark controls, blue chart and compact numeric rail |
| Blueprint | `ce8e3899` | Full-width forecast with horizontally scrolling account navigation |
| Ledger | `211e8ff5` | Seven-column breakdown above the chart, yearly rows visible below |
| Signal | `a6020fdb` | Black navigation rail, white workspace, orange series and mark |
| Axis | `c3c47310` | Large indigo plot with a right-hand account inspector |

The shared branch also has a follow-up hover test and compact capture mode in `70ed506`. Preserve those checks when integrating the chosen candidate.
