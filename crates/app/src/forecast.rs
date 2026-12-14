mod assembly;
mod chart;
mod contour;
mod data;
mod results;
mod ruler;

use crate::design::{ACCENT, INK, LINE, LOSS, MUTED, PALE, PAPER, Print, Studio};
pub(crate) use assembly::Assembly;
pub(crate) use contour::Contours;
pub(crate) use ruler::horizon;

#[cfg(test)]
mod tests;

use std::{rc::Rc, sync::Arc};

use gpui_kit::{
    App, Div, ElementId, Entity, FontFeatures, FontWeight, Role, Stateful, Window,
    base::TestSupportExt,
    component::{Icon, IconName, tooltip::Tooltip},
    div,
    prelude::*,
    px, rgb,
};
use retirement_core::{date::CalendarDate, scenario::Scenario};

use chart::Chart;
use data::Projection;
use results::Results;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn money(amount: f64) -> String {
    grouped(amount, 0)
}

fn grouped(amount: f64, precision: usize) -> String {
    if !amount.is_finite() {
        return "—".into();
    }
    let digits = format!("{:.precision$}", amount.abs());
    let whole = digits.find('.').unwrap_or(digits.len());
    let negative = amount < 0. && digits.bytes().any(|byte| byte > b'0');
    let mut text = String::from(if negative { "-$" } else { "$" });
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && i < whole && (whole - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(ch);
    }
    text
}

fn amount_text(value: f64) -> String {
    if value.abs() >= 1e12 {
        format!("${value:.3e}")
    } else {
        money(value)
    }
}

fn percent(rate: f64) -> String {
    let value = 100. * rate;
    if !value.is_finite() {
        return format!("{rate:.2e}×");
    }
    if value.abs() > 999_999. {
        return format!("{value:.2e}%");
    }
    if value.abs() < 0.005 {
        return "0.00%".into();
    }
    format!("{value:.2}%")
}

fn date_text(date: CalendarDate) -> String {
    format!(
        "{} {}, {}",
        MONTHS[date.month() as usize - 1],
        date.day(),
        date.year()
    )
}

fn row() -> Div {
    div().flex().items_center()
}

fn column() -> Div {
    div().flex().flex_col()
}

fn label() -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(18.))
        .text_color(rgb(MUTED))
}

fn title() -> Div {
    div()
        .text_size(px(16.))
        .line_height(px(22.))
        .font_weight(FontWeight::SEMIBOLD)
}

fn panel() -> Div {
    column()
        .w_full()
        .flex_none()
        .bg(rgb(PAPER))
        .border_1()
        .border_color(rgb(LINE))
}

fn button(id: impl Into<ElementId>) -> Stateful<Div> {
    row()
        .id(id)
        .role(Role::Button)
        .cursor_pointer()
        .tab_index(0)
        .focus_visible(|style| style.bg(rgb(crate::design::FOCUS)))
}

fn switch() -> Div {
    row()
        .flex_none()
        .gap(px(1.))
        .bg(rgb(LINE))
        .border_1()
        .border_color(rgb(LINE))
}

fn choice(id: &'static str, text: &'static str, active: bool) -> Stateful<Div> {
    button(id)
        .aria_label(text)
        .aria_selected(active)
        .px(px(14.))
        .h(px(30.))
        .text_size(px(12.))
        .line_height(px(17.))
        .font_weight(FontWeight::MEDIUM)
        .bg(rgb(PAPER))
        .text_color(rgb(MUTED))
        .when(active, |item| item.bg(rgb(ACCENT)).text_color(rgb(PAPER)))
        .when(!active, |item| {
            item.hover(|style| style.bg(rgb(PALE)).text_color(rgb(ACCENT)))
        })
        .focus_visible(|style| style.bg(rgb(crate::design::FOCUS)).text_color(rgb(INK)))
        .child(text)
}

pub struct Forecast {
    projection: Rc<Projection>,
    chart: Entity<Chart>,
    results: Results,
    ruler: ruler::Ruler,
}

impl Forecast {
    pub fn build(
        scenario: Rc<Scenario>,
        account_id: Option<&str>,
        studio: Studio,
        cx: &mut App,
    ) -> Result<Entity<Self>, String> {
        let projection = Rc::new(Projection::new(scenario, account_id)?);
        Ok(cx.new(|cx| Self {
            chart: cx.new(|_| Chart::new(Rc::clone(&projection), studio)),
            ruler: ruler::Ruler::new(&projection, cx),
            projection,
            results: Results::default(),
        }))
    }

    pub fn choose_design(&mut self, studio: Studio, cx: &mut Context<Self>) {
        self.chart.update(cx, |chart, cx| {
            chart.choose_design(studio);
            cx.notify();
        });
        cx.notify();
    }

    fn summary(&self, studio: Studio) -> Div {
        let data = &self.projection;
        let totals = data.baseline.period(0..data.baseline.months.len());
        let estimated = data.accounts.iter().any(|account| data.estimated(account));
        let opening = if estimated {
            "Est. starting balance"
        } else {
            "Starting balance"
        };
        row()
            .border_t_1()
            .border_color(rgb(LINE))
            .border_b_1()
            .py(px(match studio {
                Studio::Contour => 16.,
                Studio::Mosaic => 15.,
                _ => 20.,
            }))
            .gap(px(24.))
            .children(
                [
                    metric(opening, amount_text(totals.opening), INK, None),
                    metric("Contributions", amount_text(totals.deposits), INK, None),
                    metric(
                        "Interest",
                        amount_text(totals.interest),
                        if totals.interest < 0. { LOSS } else { ACCENT },
                        None,
                    ),
                    metric(
                        if data.portfolio {
                            "Effective rate"
                        } else {
                            "Annual return"
                        },
                        data.rate.map_or_else(|| "N/A".into(), percent),
                        INK,
                        data.portfolio.then(|| rate_help(data)),
                    ),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    item.flex_1().when(index > 0, |cell| {
                        cell.border_l_1().border_color(rgb(LINE)).pl(px(24.))
                    })
                }),
            )
    }

    fn breakdown(&self, studio: Studio) -> Div {
        let dense = matches!(studio, Studio::Mosaic | Studio::Contour);
        let data = &self.projection;
        let total = data.baseline.closing();
        let cell = || div().flex_1().min_w_0().text_right().truncate();
        let name = || row().w(gpui_kit::relative(0.32)).min_w_0().gap(px(9.));
        column()
            .flex_none()
            .child(title().child("Account breakdown"))
            .child(
                row()
                    .pt(px(if dense { 10. } else { 16. }))
                    .pb(px(if dense { 7. } else { 9. }))
                    .text_color(rgb(MUTED))
                    .text_size(px(12.))
                    .child(name().child("Account"))
                    .child(cell().child("Starting balance"))
                    .child(cell().child("Annual return"))
                    .child(cell().child("Final share"))
                    .child(cell().child("Projected")),
            )
            .children(data.accounts.iter().map(|holding| {
                let account = data.account(holding);
                let closing = holding.balances[data.baseline.months.len()];
                let share = (total > 0.).then(|| closing / total);
                let fraction_text =
                    share.map_or_else(|| "—".into(), |fraction| format!("{:.1}%", fraction * 100.));
                let estimate = data
                    .estimated(holding)
                    .then(|| format!("Estimated from {}", date_text(account.balance_as_of())));
                let description = format!(
                    "{}, starting balance {}{}, annual return {}, final share {}, projected {}",
                    account.name(),
                    amount_text(holding.balances[0]),
                    estimate
                        .as_ref()
                        .map(|text| format!(", {text}"))
                        .unwrap_or_default(),
                    percent(holding.rate),
                    fraction_text,
                    amount_text(closing)
                );
                row()
                    .id(format!("breakdown-{}", account.id()))
                    .role(Role::Label)
                    .aria_label(description)
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .py(px(if dense { 8. } else { 12. }))
                    .child(
                        name()
                            .child(studio.swatch(holding.color(studio), holding.print))
                            .child(
                                column()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(account.name().to_owned()),
                                    )
                                    .when_some(estimate, |col, estimate| {
                                        col.child(label().truncate().child(estimate))
                                    }),
                            ),
                    )
                    .child(cell().child(amount_text(holding.balances[0])))
                    .child(cell().child(percent(holding.rate)))
                    .child(
                        row()
                            .flex_1()
                            .min_w_0()
                            .justify_end()
                            .gap(px(10.))
                            .when_some(share, |cell, fraction| {
                                cell.child(
                                    div().w(px(58.)).h(px(5.)).bg(rgb(PALE)).child(
                                        if studio == Studio::Cadence {
                                            holding.print.swatch()
                                        } else {
                                            div().bg(rgb(holding.color(studio)))
                                        }
                                        .h_full()
                                        .w(gpui_kit::relative(fraction as f32)),
                                    ),
                                )
                            })
                            .child(div().w(px(46.)).text_right().child(fraction_text)),
                    )
                    .child(
                        cell()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(amount_text(closing)),
                    )
            }))
    }
}

fn rate_help(data: &Projection) -> Div {
    let help = if data.rate.is_some() {
        "The annual return that would give the same final balance if you combined these accounts and contributions."
    } else {
        "No money is held long enough for the return to affect the final balance."
    };
    row().child(
        row()
            .id("forecast-effective-rate-info")
            .role(Role::Image)
            .aria_label(help)
            .tooltip(move |window, cx| Tooltip::new(help).max_w(px(286.)).build(window, cx))
            .child(Icon::new(IconName::Info).size(px(13.))),
    )
}

fn metric(name: &'static str, amount: String, color: u32, help: Option<Div>) -> Div {
    column()
        .min_w_0()
        .gap(px(3.))
        .child(
            label()
                .truncate()
                .child(row().gap(px(4.)).child(name).children(help)),
        )
        .child(
            div()
                .id(name)
                .role(Role::Label)
                .aria_label(format!("{name} {amount}"))
                .text_size(px(22.))
                .line_height(px(28.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(color))
                .truncate()
                .child(amount),
        )
}

impl Render for Forecast {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let studio = self.chart.read(cx).studio;
        let data = &self.projection;
        column()
            .id("forecast")
            .test_support()
            .tab_group()
            .w_full()
            .flex_none()
            .gap(px(match studio {
                Studio::Contour => 22.,
                Studio::Mosaic => 20.,
                _ => 28.,
            }))
            .text_size(px(13.))
            .line_height(px(19.))
            .font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
            .text_color(rgb(INK))
            .map(|view| {
                if data.accounts.is_empty() {
                    return view.child(
                        panel()
                            .p(px(24.))
                            .gap(px(6.))
                            .child(title().child("No accounts in this forecast"))
                            .child(label().child(
                                "Include an account in the portfolio to see its projected balance.",
                            )),
                    );
                }
                view.child(
                    column()
                        .flex_none()
                        .when(studio == Studio::Timeline, |view| {
                            view.child(self.ruler.render(data, window, cx))
                        })
                        .child(self.chart.clone())
                        .child(self.summary(studio)),
                )
                .when(data.portfolio, |view| view.child(self.breakdown(studio)))
                .child(self.results.render(data, studio, cx))
            })
    }
}
