use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, Bounds, Div, ElementId, FontWeight, Pixels, Point, Role, SharedString, Window,
    base::TestSupportExt,
    component::chart::AreaChart,
    component::plot::{Plot, PlotElement, TooltipState},
    div, linear_color_stop, linear_gradient,
    prelude::*,
    px, rgb, rgba,
};

mod allocation;

use super::{
    ACCENT, Design, INK, LINE, MONTHS, MUTED, amount_text, choice, column, data::Projection,
    date_text, label, percent, row, switch,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Accounts,
    Growth,
    Range,
}

struct CrosshairChart(AreaChart<usize, SharedString, f64>);

impl IntoElement for CrosshairChart {
    type Element = PlotElement<Self>;
    fn into_element(self) -> Self::Element {
        PlotElement::new(self)
    }
}

impl Plot for CrosshairChart {
    fn id(&self) -> Option<ElementId> {
        Plot::id(&self.0)
    }
    fn accessibility_label(&self) -> Option<SharedString> {
        Plot::accessibility_label(&self.0)
    }

    fn prepaint(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        self.0.prepaint(bounds, window, cx)
    }
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        self.0.paint(bounds, window, cx);
    }
    fn tooltip_state(
        &self,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        cx: &App,
    ) -> Option<TooltipState> {
        let mut state = self.0.tooltip_state(position, bounds, cx)?;
        state.dots.clear();
        Some(state)
    }
    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        self.0.tooltip(state, cursor, bounds, window, cx)
    }
}

struct Layer {
    name: String,
    color: u32,
    fill: u32,
    amounts: Rc<[f64]>,
    heights: Rc<[f64]>,
}

impl Layer {
    fn new(name: String, color: u32, amounts: Rc<[f64]>) -> Self {
        Self {
            name,
            color,
            fill: color,
            heights: Rc::clone(&amounts),
            amounts,
        }
    }
}

pub(super) struct Chart {
    pub(super) design: Design,
    data: Rc<Projection>,
    mode: Mode,
    modes: Vec<Mode>,
    ticks: Rc<[SharedString]>,
    layers: Rc<[Layer]>,
    highlighted: Option<usize>,
}

impl Chart {
    pub fn new(data: Rc<Projection>, design: Design) -> Self {
        let mut modes = Vec::new();
        let losses = data.baseline.months.iter().any(|row| row.interest() < 0.);
        if data.accounts.len() > 1 || losses {
            modes.push(Mode::Accounts);
        }
        if !losses {
            modes.push(Mode::Growth);
        }
        if data.scenario.interest().variance() > 0. {
            modes.push(Mode::Range);
        }
        let mode = modes[0];
        let ticks = axis_dates(&data);
        let layers = layers(&data, mode, design);
        Self {
            design,
            data,
            mode,
            modes,
            ticks,
            layers,
            highlighted: None,
        }
    }

    pub(super) fn set_design(&mut self, design: Design) {
        self.highlighted = None;
        self.design = design;
        self.layers = layers(&self.data, self.mode, design);
    }

    fn select(&mut self, mode: Mode) {
        if self.mode != mode {
            self.highlighted = None;
            self.mode = mode;
            self.layers = layers(&self.data, mode, self.design);
        }
    }

    fn controls(&self, cx: &Context<Self>) -> Div {
        switch().children(self.modes.iter().map(|&mode| {
            let (id, text) = match mode {
                Mode::Accounts if self.data.accounts.len() == 1 => ("chart-balance", "Balance"),
                Mode::Accounts => ("chart-accounts", "Accounts"),
                Mode::Growth => ("chart-growth", "Growth"),
                Mode::Range => ("chart-range", "Return range"),
            };
            choice(id, text, self.mode == mode)
                .when(self.design == Design::Mosaic, |button| button.px(px(10.)))
                .test_support()
                .on_click(cx.listener(move |chart, _, _, cx| {
                    chart.select(mode);
                    cx.notify();
                }))
        }))
    }

    fn plot(&self) -> CrosshairChart {
        let ceiling = upper_bound(
            self.layers
                .iter()
                .flat_map(|layer| layer.heights.iter())
                .copied()
                .fold(0., f64::max),
        );
        let ticks = Rc::clone(&self.ticks);
        let data = Rc::clone(&self.data);
        let layers = Rc::clone(&self.layers);
        let mode = self.mode;
        let design = self.design;
        let description = match mode {
            Mode::Accounts => "Projected balances by account",
            Mode::Growth => "Starting balance, contributions and interest",
            Mode::Range => "Lower, baseline and higher projected balances",
        };
        let tick_count = if self.ticks.len() > 96 { 7 } else { 5 };
        let chart = AreaChart::new(0..ticks.len())
            .id("forecast-area")
            .accessibility_label(format!(
                "{description} through {}",
                date_text(data.scenario.end_date())
            ))
            .appear(false)
            .linear()
            .x(move |&index| ticks[index].clone())
            .x_tick_count(tick_count)
            .grid_columns(tick_count - 1)
            .grid_dashed(true)
            .y_axis(true)
            .y_domain(0., ceiling)
            .y_padding(0., 0.)
            .y_tick_format(axis_money)
            .tooltip_content(move |&index, _, _| tooltip(&data, &layers, mode, index, design));
        let chart = self
            .layers
            .iter()
            .enumerate()
            .rev()
            .fold(chart, |chart, (i, layer)| {
                let layers = Rc::clone(&self.layers);
                let ink = |color| {
                    if self.highlighted.is_some_and(|index| index != i) {
                        rgb(color).blend(rgba(0xffffffcd))
                    } else {
                        rgb(color)
                    }
                };
                let chart = chart
                    .y(move |&index| layers[i].heights[index])
                    .stroke(ink(layer.color));
                let fill = ink(layer.fill);
                match design {
                    Design::Mosaic => chart.fill(fill),
                    Design::Index => chart.fill(linear_gradient(
                        180.,
                        linear_color_stop(fill.blend(rgba(0xffffff2a)), 0.),
                        linear_color_stop(fill.blend(rgba(0xffffff66)), 1.),
                    )),
                }
            });
        CrosshairChart(chart)
    }

    fn header(&self, window: &Window, cx: &Context<Self>) -> Div {
        let data = &self.data;
        let balance = amount_text(data.baseline.closing());
        let heading = format!(
            "Projected balance on {}",
            date_text(data.scenario.end_date())
        );
        let range = (data.scenario.interest().variance() > 0.).then(|| {
            let text = range_text(data);
            label()
                .id("forecast-range")
                .role(Role::Label)
                .aria_label(text.clone())
                .child(text)
        });
        let mosaic = self.design == Design::Mosaic;
        let size = match self.design {
            Design::Index if balance.len() > 13 => 32.,
            Design::Index => 46.,
            Design::Mosaic => match balance.len() {
                0..=10 if !crate::design::compact(window) => 64.,
                0..=10 => 52.,
                11..=13 if !crate::design::compact(window) => 48.,
                _ => 36.,
            },
        };
        let total = div()
            .id("forecast-total")
            .role(Role::Label)
            .aria_label(format!("{heading}, {balance}"))
            .test_support()
            .text_size(px(size))
            .line_height(px(if mosaic { size + 8. } else { 54. }))
            .font_weight(if mosaic {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .child(balance);
        let header = column()
            .min_w_0()
            .gap(px(if mosaic { 5. } else { 3. }))
            .child(
                label()
                    .text_size(px(if mosaic { 14. } else { 13. }))
                    .font_weight(FontWeight::MEDIUM)
                    .child(heading),
            )
            .child(total);
        if self.design == Design::Index {
            let legend =
                row()
                    .flex_wrap()
                    .gap_x(px(18.))
                    .gap_y(px(6.))
                    .children(self.layers.iter().map(|layer| {
                        row()
                            .gap(px(7.))
                            .child(self.design.swatch(layer.color))
                            .child(
                                div()
                                    .text_color(rgb(INK))
                                    .max_w(px(150.))
                                    .truncate()
                                    .text_size(px(12.))
                                    .child(layer.name.to_owned()),
                            )
                    }));
            return column()
                .w_full()
                .flex_none()
                .child(
                    row()
                        .justify_between()
                        .child(header)
                        .when(self.modes.len() > 1, |header| {
                            header.child(self.controls(cx))
                        }),
                )
                .child(
                    row()
                        .mt(px(5.))
                        .flex_wrap()
                        .justify_between()
                        .gap(px(8.))
                        .children(range)
                        .child(legend),
                );
        }
        let side = ((window.viewport_size().width.as_f32() - 380.) / 10.)
            .floor()
            .clamp(62., 90.);
        let shares = self.shares();
        let header = header.flex_1().children(range);
        column()
            .w_full()
            .flex_none()
            .child(
                row()
                    .gap(px(18.))
                    .child(header)
                    .min_h(px(side * 2.))
                    .when(self.mode == Mode::Range, |hero| {
                        hero.child(self.range_balances(side))
                    })
                    .when(!shares.is_empty(), |hero| {
                        hero.child(self.allocation(&shares, side, cx))
                    }),
            )
            .child(
                row()
                    .mt(px(16.))
                    .gap(px(8.))
                    .child(self.allocation_legend(&shares, cx))
                    .when(self.modes.len() > 1, |header| {
                        header.child(self.controls(cx))
                    }),
            )
    }
}

impl Render for Chart {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (height, above, below) = match self.design {
            Design::Index => (255., 24., 25.),
            Design::Mosaic if crate::design::compact(window) && !self.data.portfolio => {
                (186., 16., 16.)
            }
            Design::Mosaic => (200., 16., 16.),
        };
        self.header(window, cx).child(
            div()
                .id("forecast-plot")
                .test_support()
                .w_full()
                .h(px(height))
                .mt(px(above))
                .mb(px(below))
                .child(self.plot()),
        )
    }
}

fn layers(data: &Projection, mode: Mode, design: Design) -> Rc<[Layer]> {
    let base = &data.baseline;
    let boundaries = 0..base.months.len() + 1;
    let mut layers = match mode {
        Mode::Accounts => {
            let mut layers = Vec::new();
            for (i, holding) in data.accounts.iter().enumerate() {
                if i == 5 && data.accounts.len() > 6 {
                    let rest = &data.accounts[i..];
                    let amounts = boundaries
                        .clone()
                        .map(|j| {
                            rest.iter()
                                .fold(0., |sum, account| sum + account.balances[j])
                        })
                        .collect();
                    layers.push(Layer::new(
                        format!("{} other accounts", rest.len()),
                        MUTED,
                        amounts,
                    ));
                    break;
                }
                layers.push(Layer::new(
                    data.account(holding).name().to_owned(),
                    design.color(holding.index),
                    Rc::clone(&holding.balances),
                ));
            }
            layers
        }
        Mode::Growth => vec![
            Layer::new(
                "Starting balance".into(),
                design.color(2),
                vec![base.opening; boundaries.len()].into(),
            ),
            Layer::new(
                "Contributions".into(),
                design.color(1),
                std::iter::once(0.)
                    .chain(base.months.iter().map(|m| m.contributions()))
                    .collect(),
            ),
            Layer::new(
                "Interest".into(),
                design.color(0),
                std::iter::once(0.)
                    .chain(base.months.iter().map(|m| m.interest()))
                    .collect(),
            ),
        ],
        Mode::Range => {
            return [
                ("Lower", 0x707070, 0xf3f4f6, &data.lower),
                ("Baseline", ACCENT, 0xa2c6ff, base),
                ("Higher", design.color(0), 0xdae9ff, &data.higher),
            ]
            .into_iter()
            .map(|(name, color, fill, series)| {
                let amounts = boundaries.clone().map(|i| series.balance(i)).collect();
                Layer {
                    fill,
                    ..Layer::new(name.into(), color, amounts)
                }
            })
            .collect();
        }
    };
    if let Some((top, rest)) = layers.split_last_mut() {
        let mut running = vec![0.; boundaries.len()];
        for layer in rest {
            layer.heights = running
                .iter_mut()
                .zip(layer.amounts.iter())
                .map(|(sum, amount)| {
                    *sum += amount;
                    *sum
                })
                .collect();
        }
        top.heights = boundaries.map(|i| base.balance(i)).collect();
    }
    layers.into()
}

fn range_text(data: &Projection) -> String {
    let variance = data.scenario.interest().variance() * 100.;
    let range = format!(
        "{} – {}",
        amount_text(data.lower.closing()),
        amount_text(data.higher.closing())
    );
    if !(0.0001..1e6).contains(&variance) {
        return format!("Projected range of {range}");
    }
    let points = if variance == 1. { "point" } else { "points" };
    let scale = format!("{variance:.4}");
    let shift = scale.trim_end_matches('0').trim_end_matches('.');
    format!("{range} if returns shift by ±{shift} percentage {points}")
}

fn axis_dates(data: &Projection) -> Rc<[SharedString]> {
    let months = &data.baseline.months;
    let start = data.scenario.today();
    let end = data.scenario.end_date();
    (0..=months.len())
        .map(|i| {
            let (year, month) = if i == months.len() {
                (end.year(), end.month())
            } else {
                (months[i].year(), months[i].month())
            };
            if months.len() <= 6 && (i == 0 || i == months.len()) {
                date_text(if i == 0 { start } else { end }).into()
            } else if months.len() > 96 {
                year.to_string().into()
            } else {
                format!("{} {year}", MONTHS[month as usize - 1]).into()
            }
        })
        .collect()
}

fn upper_bound(peak: f64) -> f64 {
    let target = peak.max(1.) / 4.;
    let scale = 10_f64.powf(target.log10().floor());
    let tick = [1., 1.25, 1.5, 2., 2.5, 3., 4., 5., 6., 7.5, 8., 10.]
        .into_iter()
        .find(|factor| factor * scale >= target)
        .unwrap_or(10.);
    (tick * scale * 4.).min(f64::MAX)
}

fn axis_money(value: f64) -> String {
    if value >= 1e15 {
        return format!("${value:.2e}");
    }
    let (unit, suffix) = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")]
        .into_iter()
        .find(|(unit, _)| value >= *unit)
        .unwrap_or((1., ""));
    let number = format!("{:.3}", value / unit);
    format!(
        "${}{suffix}",
        number.trim_end_matches('0').trim_end_matches('.')
    )
}

fn tooltip(
    data: &Projection,
    layers: &[Layer],
    mode: Mode,
    index: usize,
    design: Design,
) -> impl IntoElement + use<> {
    let months = &data.baseline.months;
    let when = if index == 0 {
        date_text(data.scenario.today())
    } else if index == months.len() {
        date_text(data.scenario.end_date())
    } else {
        let next = months[index];
        format!("{} 1, {}", MONTHS[next.month() as usize - 1], next.year())
    };
    let (rate_label, rate) = if data.portfolio {
        let year = months[index.saturating_sub(1)].year();
        let result = &data.years[(year - data.scenario.today().year()) as usize];
        let month = MONTHS[months[result.months.end - 1].month() as usize - 1];
        (
            format!("{month} {year} weighted rate"),
            result.weighted_rate,
        )
    } else {
        ("Annual return".into(), data.rate)
    };
    column()
        .id("forecast-tooltip")
        .role(Role::Tooltip)
        .aria_label(when.clone())
        .test_support()
        .w(px(224.))
        .p(px(4.))
        .gap(px(5.))
        .text_color(rgb(INK))
        .text_size(px(12.))
        .line_height(px(17.))
        .child(
            row()
                .justify_between()
                .font_weight(FontWeight::SEMIBOLD)
                .child(when)
                .child(amount_text(data.baseline.balance(index))),
        )
        .when(layers.len() > 1, |view| {
            view.children(layers.iter().map(|layer| {
                row()
                    .gap(px(7.))
                    .child(design.swatch(layer.color))
                    .child(
                        label()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .child(layer.name.to_owned()),
                    )
                    .child(amount_text(layer.amounts[index]))
            }))
        })
        .when(mode != Mode::Growth && index > 0, |view| {
            view.child(
                row()
                    .justify_between()
                    .child(label().child("Contributions"))
                    .child(amount_text(data.baseline.months[index - 1].contributions())),
            )
        })
        .child(
            row()
                .border_t_1()
                .border_color(rgb(LINE))
                .pt(px(5.))
                .justify_between()
                .child(label().child(rate_label))
                .child(rate.map_or_else(|| "—".into(), percent)),
        )
}

#[cfg(test)]
mod tests {
    use super::super::tests::{file, scenario};
    use super::{Chart, Mode, Projection, axis_money, upper_bound};
    use serde_json::json;

    #[gpui_kit::test]
    fn hover_keeps_the_datum_and_crosshair_without_round_markers(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        use gpui_kit::{Bounds, component::plot::Plot, point, px, size};
        cx.update(crate::design::init);
        cx.update(|cx| {
            let data = Projection::new(scenario(file()), None).unwrap();
            let plot = Chart::new(data.into(), crate::design::Design::Index).plot();
            let bounds = Bounds::new(point(px(0.), px(0.)), size(px(700.), px(250.)));
            let cursor = bounds.center();
            let state = plot.tooltip_state(cursor, bounds, cx).unwrap();
            let original = plot.0.tooltip_state(cursor, bounds, cx).unwrap();
            assert_eq!(state.index, original.index);
            assert_eq!(state.cross_line, original.cross_line);
            assert!(state.dots.is_empty());
            assert_eq!(
                plot.accessibility_label(),
                Plot::accessibility_label(&plot.0)
            );
        });
    }

    #[test]
    fn stacked_heights_and_unstacked_tooltip_values_are_distinct() {
        let data = Projection::new(scenario(file()), None).unwrap();
        let mut chart = Chart::new(data.into(), crate::design::Design::Index);
        assert_eq!(chart.mode, Mode::Accounts);
        assert_eq!(chart.layers[1].amounts[0], 25_000.);
        assert_eq!(chart.layers[1].heights[0], chart.data.baseline.opening);
        chart.select(Mode::Growth);
        for (i, row) in chart.data.baseline.months.iter().enumerate() {
            assert_eq!(chart.layers[1].amounts[i + 1], row.contributions());
            assert_eq!(
                chart.layers[1].heights[i + 1],
                chart.data.baseline.opening + row.contributions()
            );
            assert_eq!(chart.layers[2].amounts[i + 1], row.interest());
            assert_eq!(chart.layers[2].heights[i + 1], row.balance());
        }
        chart.select(Mode::Range);
        assert_eq!(chart.layers[0].heights[0], chart.data.lower.opening);
        assert_eq!(chart.layers[1].heights[0], chart.data.baseline.opening);
        assert_eq!(chart.layers[2].heights[0], chart.data.higher.opening);
    }

    #[test]
    fn losses_plot_the_actual_balance_and_zero_variance_omits_the_range() {
        let mut raw = file();
        raw["interest"] = json!({ "annualRate": -0.08 });
        let data = Projection::new(scenario(raw), Some("ira")).unwrap();
        let chart = Chart::new(data.into(), crate::design::Design::Index);
        assert_eq!(chart.modes, [Mode::Accounts]);
        assert_eq!(
            chart.layers[0].heights.last(),
            Some(&chart.data.baseline.closing())
        );
    }

    #[test]
    fn dollar_ticks_preserve_fractional_units_and_cover_the_peak() {
        assert_eq!(axis_money(0.), "$0");
        assert_eq!(axis_money(12.5), "$12.5");
        assert_eq!(axis_money(500_000.), "$500K");
        assert_eq!(axis_money(1_250_000.), "$1.25M");
        for peak in [0., 0.01, 1000., 3_000_119., f64::MAX] {
            let bound = upper_bound(peak);
            assert!(bound.is_finite() && bound > 0. && bound >= peak);
        }
    }
}
