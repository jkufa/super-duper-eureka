use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Window};
use retirement_core::date::CalendarDate;
use retirement_core::scenario::Compounding;

use super::controls::{DATE, Field, Problem, Unit, hint, percent, row, section, segments};
use super::{Editor, Form, Rows};
use crate::model::{Interest, Plan, Salary};

pub(super) struct Assumptions {
    exact: bool,
    years: Field,
    end: Field,
    rate: Field,
    variance: Field,
    compounding: Compounding,
    salary: Field,
    raised: Field,
    as_of: Field,
}

impl Assumptions {
    pub fn new(
        plan: &Plan,
        today: CalendarDate,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Self {
        let end = CalendarDate::parse(&plan.end_date);
        let years = end.map_or(30, |date| (date.year() - today.year()).max(1));
        Self {
            exact: end.is_none_or(|d| (d.month(), d.day()) != (1, 1)),
            years: Field::new("plan-years", years.to_string(), "30", window, cx),
            end: Field::new("plan-end", plan.end_date.to_owned(), DATE, window, cx),
            rate: Field::new(
                "plan-rate",
                percent(plan.interest.annual_rate),
                "6",
                window,
                cx,
            ),
            variance: Field::new(
                "plan-variance",
                percent(plan.interest.variance),
                "2",
                window,
                cx,
            ),
            compounding: plan.interest.compounding,
            salary: Field::dollars(
                "plan-salary",
                Some(plan.salary.annual_base),
                "0",
                window,
                cx,
            ),
            raised: Field::new(
                "plan-raise",
                percent(plan.salary.annual_raise_rate),
                "0",
                window,
                cx,
            ),
            as_of: Field::new(
                "plan-salary-date",
                plan.salary.as_of.to_owned(),
                DATE,
                window,
                cx,
            ),
        }
    }

    pub fn conceals(&self) -> bool {
        self.salary.concealed()
    }

    pub fn horizon(&self) -> &Field {
        if self.exact { &self.end } else { &self.years }
    }

    fn end_date(&self, today: CalendarDate, cx: &App) -> Result<CalendarDate, Problem> {
        if self.exact {
            let date = self.end.date("the end date", cx)?;
            return if date > today {
                Ok(date)
            } else {
                Err(self.end.invalid(format!("Choose a date after {today}.")))
            };
        }
        let max = 9999 - today.year();
        self.years
            .text(cx)
            .parse::<i16>()
            .ok()
            .filter(|years| (1..=max).contains(years))
            .and_then(|years| CalendarDate::new(today.year() + years, 1, 1))
            .ok_or_else(|| {
                self.years
                    .invalid(format!("Enter a whole number of years from 1 to {max}."))
            })
    }

    pub fn apply(&self, plan: &mut Plan, today: CalendarDate, cx: &App) -> Result<(), Problem> {
        plan.end_date = self.end_date(today, cx)?.to_string();
        let annual_rate = self.rate.rate("Annual return", cx)?;
        let variance = self.variance.rate("Variance", cx)?;
        if variance < 0. {
            return Err(self.variance.invalid("Variance must be zero or more."));
        }
        if annual_rate - variance <= -1. {
            return Err(self
                .variance
                .invalid("Annual return minus variance must stay above −100%."));
        }
        if let Some(account) = plan.accounts.iter().find(|account| {
            account
                .annual_rate
                .is_some_and(|rate| rate - variance <= -1.)
        }) {
            return Err(self.variance.invalid(format!(
                "Reduce variance to keep the lower return for {} above −100%.",
                account.name
            )));
        }
        plan.interest = Interest {
            annual_rate,
            variance,
            compounding: self.compounding,
        };
        plan.salary = Salary {
            annual_base: self.salary.amount("Annual salary", Unit::Dollars, cx)?,
            annual_raise_rate: self.raised.rate("Annual raise", cx)?,
            as_of: self.as_of.date("the salary date", cx)?.to_string(),
        };
        Ok(())
    }

    pub fn rows(&self, invalid: Option<&str>, today: CalendarDate, cx: &Context<Editor>) -> Rows {
        let horizon = segments(
            "Projection length",
            self.exact,
            &[
                (false, "horizon-years", "Years"),
                (true, "horizon-date", "End date"),
            ],
            move |editor, exact, window, cx| {
                if let Form::Assumptions(fields) = &mut editor.form
                    && fields.exact != exact
                {
                    if let Ok(date) = fields.end_date(today, cx) {
                        if exact {
                            fields.end.set(date.to_string(), window, cx);
                        } else {
                            fields.years.set(
                                (date.year() - today.year()).max(1).to_string(),
                                window,
                                cx,
                            );
                        }
                    }
                    fields.exact = exact;
                    fields.horizon().focus(window, cx);
                }
            },
            cx,
        );
        let horizon_label = if self.exact {
            "End date"
        } else {
            "Years from now"
        };
        let boundary = self.end_date(today, cx).map_or_else(
            |_| "The end date is excluded.".into(),
            |end| format!("Projection stops before {end}."),
        );
        let compounding = segments(
            "Compound interest",
            self.compounding,
            &[
                (Compounding::Monthly, "compound-monthly", "Monthly"),
                (Compounding::Daily, "compound-daily", "Daily"),
            ],
            |editor, value, _, _| {
                if let Form::Assumptions(fields) = &mut editor.form {
                    fields.compounding = value;
                }
            },
            cx,
        );
        vec![
            (
                "horizon",
                row().child(horizon).child(self.horizon().render(
                    horizon_label,
                    Unit::Plain,
                    invalid,
                )),
            ),
            ("boundary", hint(boundary)),
            ("return-heading", section("Investment returns")),
            (
                "returns",
                row()
                    .child(self.rate.render("Annual return", Unit::Percent, invalid))
                    .child(self.variance.render("Variance (±)", Unit::Percent, invalid))
                    .child(compounding),
            ),
            (
                "variance-note",
                hint("Variance adds and subtracts percentage points from each account’s return."),
            ),
            ("salary-heading", section("Salary")),
            (
                "salary",
                row()
                    .child(self.salary.render("Annual salary", Unit::Dollars, invalid))
                    .child(self.raised.render("Annual raise", Unit::Percent, invalid))
                    .child(self.as_of.render("Salary as of", Unit::Plain, invalid)),
            ),
            (
                "raise-note",
                hint("Salary changes each January 1 after this date."),
            ),
        ]
    }
}
