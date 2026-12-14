use super::*;
use crate::design::{PAPER, ULTRAMARINE, figures};

impl Chart {
    pub(super) fn header(&self, window: &Window, cx: &Context<Self>) -> Div {
        let data = &self.data;
        let compact = crate::design::compact(window);
        let balance = amount_text(data.baseline.closing());
        let heading = format!(
            "Projected balance on {}",
            date_text(data.scenario.end_date())
        );
        let contour = self.studio == Studio::Contour;
        let caption = || {
            label()
                .text_size(px(
                    if self.studio == Studio::Mosaic || self.studio == Studio::Type {
                        14.
                    } else {
                        13.
                    },
                ))
                .when(contour, |v| v.text_color(rgb(PAPER)))
                .when(self.studio == Studio::Type, |v| v.text_color(rgb(INK)))
                .font_weight(FontWeight::MEDIUM)
                .child(heading.clone())
        };
        let range = (data.scenario.interest().variance() > 0.).then(|| {
            let text = range_text(data);
            label()
                .when(contour, |v| {
                    v.text_color(rgb(PAPER))
                        .max_w(px(if compact { 280. } else { 350. }))
                })
                .id("forecast-range")
                .role(Role::Label)
                .aria_label(text.clone())
                .child(text)
        });
        let controls = (self.modes.len() > 1).then(|| self.controls(cx));
        let total = |size: f32, line: f32| {
            column().min_w_0().gap(px(3.)).child(caption()).child(
                div()
                    .id("forecast-total")
                    .role(Role::Label)
                    .aria_label(format!("{heading}, {balance}"))
                    .test_support()
                    .text_size(px(size))
                    .line_height(px(line))
                    .font_weight(if matches!(self.studio, Studio::Cadence | Studio::Mosaic) {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child(balance.clone()),
            )
        };
        let legend = || {
            row()
                .flex_wrap()
                .gap_x(px(18.))
                .gap_y(px(6.))
                .children(self.layers.iter().map(|layer| {
                    row()
                        .gap(px(7.))
                        .child(self.studio.swatch(layer.color, layer.print))
                        .child(
                            div()
                                .text_color(rgb(INK))
                                .max_w(px(150.))
                                .truncate()
                                .text_size(px(12.))
                                .child(layer.name.to_owned()),
                        )
                }))
        };
        let toolbar = || {
            row()
                .justify_between()
                .gap(px(12.))
                .child(legend().flex_1().min_w_0())
        };
        match self.studio {
            Studio::Index | Studio::Cadence => column()
                .child(
                    row()
                        .justify_between()
                        .child(total(if balance.len() > 13 { 32. } else { 46. }, 54.))
                        .children(controls),
                )
                .child(
                    row()
                        .mt(px(5.))
                        .flex_wrap()
                        .justify_between()
                        .gap(px(8.))
                        .children(range)
                        .child(legend()),
                ),
            Studio::Type => {
                let header = if balance.len() <= 7 {
                    row()
                        .gap(px(20.))
                        .child(
                            column()
                                .flex_1()
                                .min_w_0()
                                .gap(px(12.))
                                .child(caption())
                                .child(figures::balance(balance, 105., &heading)),
                        )
                        .children(controls)
                } else {
                    column()
                        .gap(px(18.))
                        .child(row().justify_between().child(caption()).children(controls))
                        .child(figures::balance(
                            balance,
                            if data.portfolio { 180. } else { 156. },
                            &heading,
                        ))
                };
                column().child(header).child(
                    row()
                        .mt(px(14.))
                        .flex_wrap()
                        .justify_between()
                        .gap(px(8.))
                        .children(range)
                        .child(legend()),
                )
            }
            Studio::Timeline => toolbar()
                .mt(px(if compact { 12. } else { 20. }))
                .children(controls),
            Studio::Contour => {
                let size = match (balance.len(), compact) {
                    (14.., true) => 30.,
                    (12.., _) => 36.,
                    (_, true) => 48.,
                    (_, false) => 56.,
                };
                let art = self.contours.get_or_init(|| Contours::new(data));
                column()
                    .child(
                        column()
                            .relative()
                            .overflow_hidden()
                            .bg(rgb(ULTRAMARINE))
                            .text_color(rgb(PAPER))
                            .px(px(24.))
                            .justify_center()
                            .h(px(if compact { 156. } else { 176. }))
                            .child(art.clone().landscape())
                            .child(total(size, 64.).items_start().children(range)),
                    )
                    .child(toolbar().mt(px(16.)).children(controls))
            }
            Studio::Mosaic => {
                let side = ((window.viewport_size().width.as_f32() - 380.) / 10.)
                    .floor()
                    .clamp(62., 90.);
                let shares = self.shares();
                let size = match balance.len() {
                    0..=10 if !compact => 64.,
                    0..=10 => 52.,
                    11..=13 if !compact => 48.,
                    _ => 36.,
                };
                column()
                    .child(
                        row()
                            .gap(px(18.))
                            .min_h(px(side * 2.))
                            .child(total(size, size + 8.).flex_1().children(range))
                            .when(self.mode == Mode::Range, |v| {
                                v.child(self.range_balances(side))
                            })
                            .when(!shares.is_empty(), |v| {
                                v.child(self.allocation(&shares, side, cx))
                            }),
                    )
                    .child(
                        row()
                            .mt(px(16.))
                            .gap(px(8.))
                            .child(self.allocation_legend(&shares, cx))
                            .children(controls),
                    )
            }
            Studio::Assembly => {
                let width = if compact { 332. } else { 416. };
                let size =
                    (width / (balance.len() as f32 * 0.65)).min(if compact { 46. } else { 64. });
                let art = self.assembly.get_or_init(|| Assembly::new(data));
                let variance = data.scenario.interest().variance();
                let header = total(size, size * 1.18)
                    .w(px(width))
                    .when(variance > 0., |line| {
                        line.child(
                            label()
                                .mt(px(if compact { 7. } else { 16. }))
                                .child(range_label(variance)),
                        )
                        .child(
                            div()
                                .id("forecast-range")
                                .role(Role::Label)
                                .aria_label(range_text(data))
                                .text_size(px(if compact { 16. } else { 19. }))
                                .line_height(px(23.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!(
                                    "{} – {}",
                                    amount_text(data.lower.closing()),
                                    amount_text(data.higher.closing())
                                )),
                        )
                    });
                column()
                    .child(
                        row()
                            .justify_between()
                            .child(header)
                            .when_some(art.as_ref(), |v, art| {
                                v.child(art.view(if compact { 146. } else { 226. }))
                            }),
                    )
                    .child(
                        toolbar()
                            .mt(px(if compact { 10. } else { 20. }))
                            .border_t_1()
                            .border_color(rgb(LINE))
                            .pt(px(if compact { 10. } else { 18. }))
                            .children(controls),
                    )
            }
        }
    }
}
fn range_label(variance: f64) -> String {
    let variance = variance * 100.;
    if !(0.0001..1e6).contains(&variance) {
        return "Projected range".into();
    }
    let points = if variance == 1. { "point" } else { "points" };
    let scale = format!("{variance:.4}");
    let shift = scale.trim_end_matches('0').trim_end_matches('.');
    format!("If annual returns shift by ±{shift} percentage {points}")
}
