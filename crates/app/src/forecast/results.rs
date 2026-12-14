use std::{collections::BTreeSet, ops::Range};

use gpui_kit::{
    Div, FontWeight, Role,
    base::TestSupportExt,
    component::{Icon, IconName},
    div,
    prelude::*,
    px, rgb,
};
use retirement_core::{
    project::{Band, trace_account},
    scenario::Compounding,
    schedule::Bucket,
};

use super::{
    ACCENT, Forecast, INK, LINE, LOSS, MONTHS, MUTED, PALE, Print, Studio, amount_text, button,
    choice, column,
    data::{Holding, Period, Projection, Year},
    date_text, grouped, label, percent, row, switch, title,
};

const PAGE: usize = 40;

pub(super) struct Results {
    band: Band,
    expanded: BTreeSet<i16>,
    page: usize,
    detail: Option<Detail>,
}

struct Detail {
    month: usize,
    steps: Result<Vec<Step>, String>,
}

struct Step {
    account_id: String,
    name: String,
    index: usize,
    print: Print,
    calculation: String,
    amounts: Period,
    deposits: Vec<(String, String, f64)>,
}

impl Default for Results {
    fn default() -> Self {
        Self {
            band: Band::Baseline,
            expanded: BTreeSet::new(),
            page: 0,
            detail: None,
        }
    }
}

impl Results {
    fn toggle_month(&mut self, data: &Projection, month: usize) {
        self.detail = if self.showing(month) {
            None
        } else {
            Some(Detail {
                month,
                steps: data
                    .accounts
                    .iter()
                    .map(|holding| Step::read(data, holding, self.band, month))
                    .collect(),
            })
        };
    }

    fn showing(&self, month: usize) -> bool {
        self.detail
            .as_ref()
            .is_some_and(|detail| detail.month == month)
    }

    fn bands(&self, cx: &Context<Forecast>) -> Div {
        switch().children(
            [
                (Band::Negative, "results-lower", "Lower"),
                (Band::Baseline, "results-baseline", "Baseline"),
                (Band::Positive, "results-higher", "Higher"),
            ]
            .into_iter()
            .map(|(band, id, name)| {
                choice(id, name, self.band == band)
                    .test_support()
                    .on_click(cx.listener(move |forecast, _, _, cx| {
                        if forecast.results.band != band {
                            forecast.results.band = band;
                            forecast.results.detail = None;
                            cx.notify();
                        }
                    }))
            }),
        )
    }

    pub fn render(&self, data: &Projection, studio: Studio, cx: &Context<Forecast>) -> Div {
        let first = self.page * PAGE;
        let last = (first + PAGE).min(data.years.len());
        column()
            .flex_none()
            .pb(px(8.))
            .child(
                row()
                    .pb(px(18.))
                    .justify_between()
                    .child(
                        column()
                            .gap(px(3.))
                            .child(title().child("Yearly results"))
                            .child(
                                label()
                                    .child("Expand a year, then a month to see the calculation."),
                            ),
                    )
                    .when(data.scenario.interest().variance() > 0., |header| {
                        header.child(self.bands(cx))
                    }),
            )
            .when(data.years.len() > PAGE, |table| {
                table.child(self.pager(data, first..last, cx))
            })
            .child(
                row()
                    .px(px(24.))
                    .py(px(9.))
                    .bg(rgb(PALE))
                    .text_color(rgb(MUTED))
                    .text_size(px(12.))
                    .child(div().w(px(100.)).child("Year"))
                    .children(
                        ["Opening", "Contributions", "Interest", "Closing"]
                            .map(|name| cell().child(name)),
                    ),
            )
            .children(
                data.years[first..last]
                    .iter()
                    .map(|year| self.year(data, year, studio, cx)),
            )
    }

    fn pager(&self, data: &Projection, years: Range<usize>, cx: &Context<Forecast>) -> Div {
        row()
            .px(px(24.))
            .pb(px(12.))
            .gap(px(16.))
            .child(label().child(format!(
                "{} – {}",
                data.years[years.start].year,
                data.years[years.end - 1].year
            )))
            .children(
                [
                    ("previous-years", "Previous", self.page.checked_sub(1)),
                    (
                        "next-years",
                        "Next",
                        (years.end < data.years.len()).then_some(self.page + 1),
                    ),
                ]
                .into_iter()
                .filter_map(|(id, name, page)| {
                    page.map(|page| {
                        button(id)
                            .test_support()
                            .aria_label(format!("{name} years"))
                            .text_color(rgb(ACCENT))
                            .child(name)
                            .on_click(cx.listener(move |forecast, _, _, cx| {
                                forecast.results.page = page;
                                forecast.results.expanded.clear();
                                forecast.results.detail = None;
                                cx.notify();
                            }))
                    })
                }),
            )
    }

    fn year(&self, data: &Projection, year: &Year, studio: Studio, cx: &Context<Forecast>) -> Div {
        let number = year.year;
        let open = self.expanded.contains(&number);
        let period = data.timeline(self.band).period(year.months.clone());
        column()
            .child(
                button(format!("forecast-year-{number}"))
                    .test_support()
                    .aria_label(format!(
                        "{number} monthly results, {}",
                        period_label(&period)
                    ))
                    .aria_expanded(open)
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .px(px(24.))
                    .h(px(43.))
                    .hover(|style| style.bg(rgb(PALE)))
                    .on_click(cx.listener(move |forecast, _, _, cx| {
                        let state = &mut forecast.results;
                        if !state.expanded.remove(&number) {
                            state.expanded.insert(number);
                        }
                        cx.notify();
                    }))
                    .child(disclosure(open).child(number.to_string()))
                    .children(figures(&period, false)),
            )
            .when(open, |table| {
                table.children(
                    year.months
                        .clone()
                        .map(|month| self.month(data, month, studio, cx)),
                )
            })
    }

    fn month(
        &self,
        data: &Projection,
        index: usize,
        studio: Studio,
        cx: &Context<Forecast>,
    ) -> Div {
        let timeline = data.timeline(self.band);
        let current = timeline.months[index];
        let name = MONTHS[current.month() as usize - 1];
        let period = timeline.period(index..index + 1);
        let open = self.showing(index);
        column()
            .bg(rgb(PALE))
            .child(
                button(format!(
                    "forecast-month-{}-{:02}",
                    current.year(),
                    current.month()
                ))
                .test_support()
                .aria_label(format!(
                    "{name} {} calculation, {}",
                    current.year(),
                    period_label(&period)
                ))
                .aria_expanded(open)
                .text_size(px(12.))
                .text_color(rgb(crate::design::MUTED))
                .px(px(24.))
                .h(px(35.))
                .hover(|style| style.bg(rgb(crate::design::PALE)))
                .on_click(cx.listener(move |forecast, _, _, cx| {
                    forecast.results.toggle_month(&forecast.projection, index);
                    cx.notify();
                }))
                .child(disclosure(open).pl(px(17.)).child(name))
                .children(figures(&period, false)),
            )
            .when_some(
                self.detail.as_ref().filter(|detail| detail.month == index),
                |table, detail| table.child(detail.render(studio)),
            )
    }
}

fn disclosure(open: bool) -> Div {
    row()
        .gap(px(8.))
        .w(px(100.))
        .font_weight(FontWeight::MEDIUM)
        .child(
            Icon::new(if open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .size(px(14.))
            .text_color(rgb(MUTED)),
        )
}

fn cell() -> Div {
    div().flex_1().min_w_0().text_right().truncate()
}

fn period_label(period: &Period) -> String {
    format!(
        "opening {}, contributions {}, interest {}, closing {}",
        amount_text(period.opening),
        amount_text(period.deposits),
        amount_text(period.interest),
        amount_text(period.closing)
    )
}

fn figures(amounts: &Period, cents: bool) -> [Div; 4] {
    let format = |amount| {
        if cents {
            grouped(amount, 2)
        } else {
            amount_text(amount)
        }
    };
    [
        cell().child(format(amounts.opening)),
        cell().child(format(amounts.deposits)),
        cell()
            .when(amounts.interest < 0., |item| item.text_color(rgb(LOSS)))
            .child(format(amounts.interest)),
        cell()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(INK))
            .child(format(amounts.closing)),
    ]
}

impl Detail {
    fn render(&self, studio: Studio) -> impl IntoElement + use<> {
        let view = column()
            .id("forecast-calculation")
            .test_support()
            .px(px(24.))
            .py(px(14.))
            .gap(px(15.))
            .text_size(px(12.))
            .bg(rgb(crate::design::SELECTED));
        match &self.steps {
            Ok(steps) => view.children(steps.iter().map(|step| step.render(studio))),
            Err(message) => view
                .role(Role::Alert)
                .aria_label(message.to_owned())
                .child(div().text_color(rgb(LOSS)).child(message.to_owned())),
        }
    }
}

impl Step {
    fn read(
        data: &Projection,
        holding: &Holding,
        band: Band,
        month: usize,
    ) -> Result<Self, String> {
        let account = data.account(holding);
        let trace = trace_account(&data.scenario, account.id().as_str(), band)
            .map_err(|error| error.to_string())?;
        let step = trace
            .iter()
            .filter(|segment| segment.from() >= data.scenario.today())
            .nth(month)
            .ok_or_else(|| format!("No calculation is available for {}.", account.name()))?;
        let (compounding, basis) = match data.scenario.interest().compounding() {
            Compounding::Monthly => ("monthly", i16::from(step.days_in_month())),
            Compounding::Daily => ("daily", step.days_in_year()),
        };
        let calculation = format!(
            "{} of {basis} days from {} · {} annual return · {compounding} compounding",
            step.days(),
            date_text(step.from()),
            percent(step.annual_rate()),
        );
        let deposits = step
            .deposits()
            .iter()
            .map(|deposit| {
                let name = account
                    .contributions()
                    .iter()
                    .find(|rule| rule.id() == deposit.rule_id())
                    .and_then(|rule| rule.name())
                    .filter(|name| !name.is_empty())
                    .unwrap_or(deposit.rule_id().as_str());
                let applied = match (deposit.bucket(), data.scenario.interest().compounding()) {
                    (Bucket::Day(day), _) => format!("Day {day}"),
                    (Bucket::Start, _) => "Before interest".into(),
                    (Bucket::End, Compounding::Monthly) => "After interest".into(),
                    (Bucket::End, Compounding::Daily) => "Last day".into(),
                };
                (
                    name.to_owned(),
                    format!("{} · {applied}", date_text(deposit.date())),
                    deposit.amount(),
                )
            })
            .collect();
        Ok(Self {
            account_id: account.id().as_str().to_owned(),
            name: account.name().to_owned(),
            index: holding.index,
            print: holding.print,
            calculation,
            amounts: Period {
                opening: step.balance_start(),
                deposits: step.contributions(),
                interest: step.interest(),
                closing: step.balance_end(),
            },
            deposits,
        })
    }

    fn render(&self, studio: Studio) -> impl IntoElement + use<> {
        let deposits = self
            .deposits
            .iter()
            .map(|(name, date, amount)| format!("{name}, {}, {date}", grouped(*amount, 2)))
            .collect::<Vec<_>>()
            .join(". ");
        let summary = format!(
            "{}, {}. Opening {}, contributions {}, interest {}, closing {}. {deposits}",
            self.name,
            self.calculation,
            grouped(self.amounts.opening, 2),
            grouped(self.amounts.deposits, 2),
            grouped(self.amounts.interest, 2),
            grouped(self.amounts.closing, 2)
        );
        column()
            .id(format!("step-{}", self.account_id))
            .role(Role::Label)
            .aria_label(summary)
            .gap(px(6.))
            .child(
                row()
                    .gap(px(8.))
                    .child(studio.swatch(studio.color(self.index), self.print))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.name.to_owned()),
                    )
                    .child(label().flex_none().child(self.calculation.to_owned())),
            )
            .child(
                row()
                    .child(label().w(px(100.)).child("Calculation"))
                    .children(figures(&self.amounts, true)),
            )
            .children(self.deposits.iter().map(|(name, date, amount)| {
                row()
                    .gap(px(10.))
                    .child(label().w(px(90.)).child("Deposit"))
                    .child(div().min_w_0().flex_1().truncate().child(name.to_owned()))
                    .child(label().child(date.to_owned()))
                    .child(
                        div()
                            .w(px(128.))
                            .text_right()
                            .truncate()
                            .child(grouped(*amount, 2)),
                    )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{file, scenario};
    use super::{Band, Projection, Step};

    #[test]
    fn inspection_skips_the_stale_segment_in_the_same_month_for_every_band() {
        let data = Projection::new(scenario(file()), Some("ira")).unwrap();
        for (band, rate) in [
            (Band::Negative, "4.00%"),
            (Band::Baseline, "6.00%"),
            (Band::Positive, "8.00%"),
        ] {
            let step = Step::read(&data, &data.accounts[0], band, 0).unwrap();
            assert_eq!(step.amounts, data.timeline(band).period(0..1));
            assert!(step.calculation.contains("17 of 31 days from Dec 15, 2026"));
            assert!(step.calculation.contains(rate));
            assert_eq!(
                step.deposits,
                [(
                    "Paycheck".into(),
                    "Dec 31, 2026 · After interest".into(),
                    100.
                )]
            );
        }
    }
}
