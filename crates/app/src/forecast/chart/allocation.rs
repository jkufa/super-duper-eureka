use super::*;
use crate::design::mosaic::{Motif, tile};

impl Chart {
    fn highlight(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        if self.highlighted != index {
            self.highlighted = index;
            cx.notify();
        }
    }

    pub(super) fn allocation(
        &self,
        shares: &[f64],
        side: f32,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let description = format!(
            "Projected shares by area. {}",
            self.layers
                .iter()
                .zip(shares)
                .map(|(layer, share)| format!("{} {:.1}%", layer.name, share * 100.))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let block = |(rank, motif)| {
            row()
                .size(px(side))
                .children(tile_slices(shares, rank).map(|(index, start, end)| {
                    div()
                        .relative()
                        .overflow_hidden()
                        .flex_none()
                        .h_full()
                        .w(px((end - start) * side))
                        .when(self.highlighted.is_some_and(|i| i != index), |d| {
                            d.opacity(0.14)
                        })
                        .on_mouse_move(
                            cx.listener(move |chart, _, _, cx| chart.highlight(Some(index), cx)),
                        )
                        .child(
                            tile(self.layers[index].color, motif)
                                .absolute()
                                .left(px(-start * side))
                                .size(px(side)),
                        )
                }))
        };
        column()
            .id("forecast-allocation")
            .role(Role::Image)
            .aria_label(description)
            .test_support()
            .flex_none()
            .on_hover(cx.listener(|chart, inside, _, cx| {
                if !inside {
                    chart.highlight(None, cx);
                }
            }))
            .children(BLOCKS.map(|line| row().children(line.map(block))))
    }

    pub(super) fn range_balances(&self, side: f32, amounts: Amounts) -> Div {
        column()
            .w(px(side * 5.))
            .gap(px(10.))
            .children(self.layers.iter().map(|layer| {
                let closing = layer.amounts[self.data.baseline.months.len()];
                row()
                    .gap(px(8.))
                    .child(crate::design::mosaic::swatch(layer.color, 14.))
                    .child(label().flex_1().child(layer.name.to_owned()))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(18.))
                            .child(amounts.projected(closing)),
                    )
            }))
    }

    pub(super) fn shares(&self) -> Vec<f64> {
        let total = self.data.baseline.closing();
        if self.mode == Mode::Range || total <= 0. {
            return Vec::new();
        }
        self.layers
            .iter()
            .map(|layer| layer.amounts[self.data.baseline.months.len()] / total)
            .collect()
    }

    pub(super) fn allocation_legend(
        &self,
        shares: &[f64],
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        row()
            .id("forecast-legend")
            .test_support()
            .flex_1()
            .min_w_0()
            .flex_wrap()
            .gap_x(px(12.))
            .gap_y(px(6.))
            .on_hover(cx.listener(|chart, inside, _, cx| {
                if !inside {
                    chart.highlight(None, cx);
                }
            }))
            .children(self.layers.iter().enumerate().map(|(i, layer)| {
                row()
                    .gap(px(6.))
                    .child(crate::design::mosaic::swatch(layer.color, 14.))
                    .child(
                        div()
                            .max_w(px(150.))
                            .truncate()
                            .text_size(px(12.))
                            .child(layer.name.to_owned()),
                    )
                    .when_some(shares.get(i), |line, share| {
                        line.on_mouse_move(
                            cx.listener(move |chart, _, _, cx| chart.highlight(Some(i), cx)),
                        )
                        .child(
                            label()
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("{:.1}%", share * 100.)),
                        )
                    })
                    .when(self.highlighted == Some(i), |line| {
                        line.bg(rgb(crate::design::SELECTED))
                    })
            }))
    }
}

const BLOCKS: [[(usize, Motif); 5]; 2] = {
    use Motif::*;
    [
        [(0, Rotor), (6, Steps), (4, Star), (2, Fold), (9, Diamond)],
        [(8, Steps), (3, Diamond), (7, Rotor), (1, Steps), (5, Rotor)],
    ]
};

fn tile_slices(shares: &[f64], rank: usize) -> impl Iterator<Item = (usize, f32, f32)> {
    let mut offset = -(rank as f64);
    shares.iter().enumerate().filter_map(move |(index, share)| {
        let start = offset.clamp(0., 1.) as f32;
        offset += share * (BLOCKS.len() * BLOCKS[0].len()) as f64;
        let end = offset.clamp(0., 1.) as f32;
        (end > start).then_some((index, start, end))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::tests::{file, scenario};
    use serde_json::json;
    #[test]
    fn mosaic_areas_preserve_fractional_shares_and_empty_layers() {
        for shares in [[0.6, 0., 0.4], [0.601, 0.252, 0.147], [0., 1., 0.]] {
            let mut areas = [0.; 3];
            for (rank, _) in BLOCKS.into_iter().flatten() {
                let mut edge = 0.;
                for (index, start, end) in tile_slices(&shares, rank) {
                    assert_eq!(start, edge);
                    assert!(end > start);
                    areas[index] += f64::from(end - start) / 10.;
                    edge = end;
                }
                assert_eq!(edge, 1.);
            }
            for (area, share) in areas.into_iter().zip(shares) {
                assert!((area - share).abs() < 1e-7);
            }
        }
    }

    #[test]
    fn empty_forecasts_and_comparisons_have_no_allocation() {
        let mut raw = file();
        raw["accounts"][0]["balance"] = json!(0.);
        raw["accounts"][0]["contributions"] = json!([]);
        raw["accounts"][2]["balance"] = json!(0.);
        let mut chart = Chart::new(
            Projection::new(scenario(raw), None).unwrap().into(),
            crate::design::Design::Mosaic,
        );
        assert!(chart.shares().is_empty());
        chart.select(Mode::Growth);
        assert!(chart.shares().is_empty());

        let mut chart = Chart::new(
            Projection::new(scenario(file()), None).unwrap().into(),
            crate::design::Design::Mosaic,
        );
        let data = &chart.data;
        let end = data.baseline.months.len();
        assert_eq!(
            chart.shares(),
            data.accounts
                .iter()
                .map(|holding| holding.balances[end] / data.baseline.closing())
                .collect::<Vec<_>>()
        );
        chart.select(Mode::Growth);
        let totals = chart.data.baseline.period(0..end);
        assert_eq!(
            chart.shares(),
            [totals.opening, totals.deposits, totals.interest].map(|value| value / totals.closing)
        );
        chart.select(Mode::Range);
        assert!(chart.shares().is_empty());
    }

    #[gpui_kit::test]
    fn hovering_the_mosaic_isolates_a_series_until_exit(cx: &mut gpui_kit::TestAppContext) {
        use gpui_kit::{px, size, test::TestWindowExt};
        cx.update(crate::design::init);
        let (chart, cx) = cx.add_window_view(|_, _| {
            Chart::new(
                Projection::new(scenario(file()), None).unwrap().into(),
                crate::design::Design::Mosaic,
            )
        });
        cx.simulate_resize(size(px(700.), px(650.)));
        cx.update(|window, cx| {
            window.render_frame(cx);
            let allocation = window.find("forecast-allocation");
            assert!(allocation.label().unwrap().contains("Workplace"));
            assert!(!allocation.label().unwrap().contains("Savings"));
            window.hover("forecast-allocation", cx);
            assert_eq!(chart.read(cx).highlighted, Some(1));
            window.hover("forecast-total", cx);
            assert_eq!(chart.read(cx).highlighted, None);
            window.click("chart-growth", cx);
            assert!(
                window
                    .find("forecast-allocation")
                    .label()
                    .unwrap()
                    .contains("Interest")
            );
            window.click("chart-range", cx);
            assert!(window.try_find("forecast-allocation").is_none());
        });
    }
}
