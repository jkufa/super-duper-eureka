use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Focusable, Window, div, px, rgb};
use retirement_core::date::CalendarDate;
use retirement_core::scenario::{
    ContributionType, GrowthCadence, GrowthKind, Placement, SalaryBasis,
};

use super::controls::{ACCENT, Choice, DATE, Field, Picker, Problem, Unit, hint, row, segments};
use super::{Editor, Form, Rows};
use crate::model::{Growth, Plan, Rule, Timing, new_id};

#[derive(Clone, Copy, PartialEq)]
enum Frequency {
    Once,
    Monthly,
    Annual,
}

#[derive(Clone, Copy, PartialEq)]
enum DepositDay {
    First,
    Last,
    Specific,
}

pub(super) struct RuleForm {
    pub id: Option<String>,
    pub name: Field,
    pub account_name: String,
    account_id: String,
    enabled: bool,
    kind: ContributionType,
    dollars: Field,
    share: Field,
    basis: Picker<SalaryBasis>,
    restore_per_contribution: bool,
    frequency: Frequency,
    on: Field,
    month: Picker<u8>,
    deposit: DepositDay,
    day: Field,
    start: Field,
    end: Field,
    growth: Option<GrowthKind>,
    dollars_growth: Field,
    points_growth: Field,
    percent_growth: Field,
    cadence: GrowthCadence,
}

fn bases(frequency: Frequency) -> Vec<Choice<SalaryBasis>> {
    let mut bases = vec![
        Choice(SalaryBasis::Annual, "Annual salary"),
        Choice(SalaryBasis::Monthly, "Monthly pay"),
        Choice(SalaryBasis::Biweekly, "Biweekly pay"),
        Choice(SalaryBasis::Weekly, "Weekly pay"),
        Choice(SalaryBasis::Daily, "Daily pay"),
    ];
    if frequency != Frequency::Once {
        bases.push(Choice(SalaryBasis::PerContribution, "Per contribution"));
    }
    bases
}

fn months() -> Vec<Choice<u8>> {
    vec![
        Choice(1, "January"),
        Choice(2, "February"),
        Choice(3, "March"),
        Choice(4, "April"),
        Choice(5, "May"),
        Choice(6, "June"),
        Choice(7, "July"),
        Choice(8, "August"),
        Choice(9, "September"),
        Choice(10, "October"),
        Choice(11, "November"),
        Choice(12, "December"),
    ]
}

impl RuleForm {
    pub fn new(
        account_id: String,
        id: Option<String>,
        plan: &Plan,
        today: CalendarDate,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Option<Self> {
        let account = plan.accounts.iter().find(|a| a.id == account_id)?;
        let rule = match &id {
            Some(id) => Some(account.contributions.iter().find(|rule| rule.id == *id)?),
            None => None,
        };
        let (frequency, day, placement) = match rule.map(|rule| &rule.timing) {
            Some(Timing::OneTime { .. }) => (Frequency::Once, None, None),
            Some(Timing::Annual { day, placement, .. }) => (Frequency::Annual, *day, *placement),
            Some(Timing::Monthly { day, placement }) => (Frequency::Monthly, *day, *placement),
            None => (Frequency::Monthly, None, Some(Placement::End)),
        };
        let deposit = match (day, placement) {
            (Some(_), _) => DepositDay::Specific,
            (None, Some(Placement::End)) => DepositDay::Last,
            _ => DepositDay::First,
        };
        let on = match rule.map(|rule| &rule.timing) {
            Some(Timing::OneTime { on }) => on.to_owned(),
            _ => today.to_string(),
        };
        let month = match rule.map(|rule| &rule.timing) {
            Some(Timing::Annual { month, .. }) => *month,
            _ => today.month() as u8,
        };
        let amount = |kind| {
            rule.filter(|r| r.contribution_type == kind)
                .map(|r| r.amount.to_string())
                .unwrap_or_default()
        };
        let basis = rule
            .filter(|r| r.contribution_type == ContributionType::SalaryPercent)
            .map_or(
                if frequency == Frequency::Once {
                    SalaryBasis::Annual
                } else {
                    SalaryBasis::PerContribution
                },
                |r| r.salary_basis.unwrap_or(SalaryBasis::Annual),
            );
        let growth = rule.and_then(|r| r.growth.as_ref());
        let amount_for = |kind: GrowthKind, base: Option<ContributionType>| {
            growth
                .filter(|g| {
                    g.kind == kind
                        && base.is_none_or(|k| rule.is_some_and(|r| r.contribution_type == k))
                })
                .map(|g| g.amount.to_string())
                .unwrap_or_default()
        };
        let start = rule.map_or_else(
            || today.to_string(),
            |r| r.start_date.clone().unwrap_or_default(),
        );
        let end = rule.and_then(|r| r.end_date.clone()).unwrap_or_default();
        Some(Self {
            id,
            account_id,
            account_name: account.name.to_owned(),
            name: Field::new(
                "rule-name",
                rule.map_or_else(|| "Contribution".into(), |r| r.name.to_owned()),
                "e.g. Employer match",
                window,
                cx,
            ),
            enabled: rule.is_none_or(|r| r.enabled),
            kind: rule.map_or(ContributionType::Flat, |r| r.contribution_type),
            dollars: Field::new(
                "rule-dollars",
                amount(ContributionType::Flat),
                "0",
                window,
                cx,
            ),
            share: Field::new(
                "rule-share",
                amount(ContributionType::SalaryPercent),
                "0",
                window,
                cx,
            ),
            basis: Picker::new(basis, bases(frequency), window, cx),
            restore_per_contribution: false,
            frequency,
            on: Field::new("rule-on", on, DATE, window, cx),
            month: Picker::new(month, months(), window, cx),
            deposit,
            day: Field::new(
                "rule-day",
                day.map_or_else(|| today.day().to_string(), |d| d.to_string()),
                "1–31",
                window,
                cx,
            ),
            start: Field::new("rule-start", start, DATE, window, cx),
            end: Field::new("rule-end", end, DATE, window, cx),
            growth: growth.map(|g| g.kind),
            dollars_growth: Field::new(
                "rule-increase",
                amount_for(GrowthKind::Flat, Some(ContributionType::Flat)),
                "0",
                window,
                cx,
            ),
            points_growth: Field::new(
                "rule-increase",
                amount_for(GrowthKind::Flat, Some(ContributionType::SalaryPercent)),
                "0",
                window,
                cx,
            ),
            percent_growth: Field::new(
                "rule-increase",
                amount_for(GrowthKind::Percent, None),
                "0",
                window,
                cx,
            ),
            cadence: growth.map_or(GrowthCadence::Annual, |g| g.cadence),
        })
    }

    fn set_frequency(&mut self, frequency: Frequency, window: &mut Window, cx: &mut App) {
        if (frequency == Frequency::Once) != (self.frequency == Frequency::Once) {
            let basis = self.basis.value(cx);
            let restore = self.restore_per_contribution && basis == SalaryBasis::Annual;
            self.restore_per_contribution = basis == SalaryBasis::PerContribution;
            self.basis.state.update(cx, |state, cx| {
                state.set_items(bases(frequency), window, cx);
                if restore {
                    state.set_selected_value(&SalaryBasis::PerContribution, window, cx);
                } else if state.selected_value().is_none() {
                    state.set_selected_value(&SalaryBasis::Annual, window, cx);
                }
            });
        }
        if self.frequency != frequency {
            match frequency {
                Frequency::Once => self.on.focus(window, cx),
                Frequency::Monthly => self.start.focus(window, cx),
                Frequency::Annual => self.month.state.focus_handle(cx).focus(window, cx),
            }
        }
        self.frequency = frequency;
    }

    fn timing(&self, original: Option<&Rule>, cx: &App) -> Result<Timing, Problem> {
        if self.frequency == Frequency::Once {
            return Ok(Timing::OneTime {
                on: self.on.date("the deposit date", cx)?.to_string(),
            });
        }
        let month = self.month.value(cx);
        let original_day = match original.map(|rule| &rule.timing) {
            Some(Timing::Annual { day, placement, .. } | Timing::Monthly { day, placement }) => {
                Some((*day, *placement))
            }
            _ => None,
        };
        let (day, placement) = match self.deposit {
            DepositDay::First if original_day == Some((None, None)) => (None, None),
            DepositDay::First => (None, Some(Placement::Start)),
            DepositDay::Last => (None, Some(Placement::End)),
            DepositDay::Specific => {
                let day = self
                    .day
                    .text(cx)
                    .parse::<u8>()
                    .ok()
                    .filter(|d| (1..=31).contains(d))
                    .ok_or_else(|| self.day.invalid("Enter a day from 1 to 31."))?;
                if self.frequency == Frequency::Annual
                    && CalendarDate::new(2000, month as i8, day as i8).is_none()
                {
                    return Err(self.day.invalid(
                        "Choose a day that exists in this month. February 29 is allowed.",
                    ));
                }
                let placement = match original_day {
                    Some((Some(_), placement)) => placement,
                    _ => None,
                };
                (Some(day), placement)
            }
        };
        Ok(match self.frequency {
            Frequency::Annual => Timing::Annual {
                month,
                day,
                placement,
            },
            _ => Timing::Monthly { day, placement },
        })
    }

    fn increase(&self) -> &Field {
        match (self.growth, self.kind) {
            (Some(GrowthKind::Percent), _) => &self.percent_growth,
            (_, ContributionType::Flat) => &self.dollars_growth,
            (_, ContributionType::SalaryPercent) => &self.points_growth,
        }
    }

    fn growth_unit(&self) -> Unit {
        match (self.growth, self.kind) {
            (Some(GrowthKind::Percent), _) => Unit::Percent,
            (_, ContributionType::Flat) => Unit::Dollars,
            (_, ContributionType::SalaryPercent) => Unit::Points,
        }
    }

    fn build(&self, original: Option<&Rule>, cx: &App) -> Result<Rule, Problem> {
        let name = self.name.required("a contribution name", cx)?;
        let (amount, salary_basis) = match self.kind {
            ContributionType::Flat => (self.dollars.amount("Deposit", Unit::Dollars, cx)?, None),
            ContributionType::SalaryPercent => {
                let share = self.share.amount("Salary share", Unit::Percent, cx)?;
                let basis = self.basis.value(cx);
                let defaulted = basis == SalaryBasis::Annual
                    && original.is_some_and(|r| {
                        r.salary_basis.is_none() && r.contribution_type == self.kind
                    });
                (share, (!defaulted).then_some(basis))
            }
        };
        let timing = self.timing(original, cx)?;
        let (start_date, end_date, growth) = if self.frequency == Frequency::Once {
            (None, None, None)
        } else {
            let start = self.start.optional_date("the start date", cx)?;
            let end = self.end.optional_date("the end date", cx)?;
            if let (Some(start), Some(end)) = (start, end)
                && end < start
            {
                return Err(self
                    .end
                    .invalid("The last deposit date can’t be before the start date."));
            }
            let growth = match self.growth {
                None => None,
                Some(_) if start.is_none() => {
                    return Err(self
                        .start
                        .invalid("Enter a start date to calculate growth."));
                }
                Some(kind) => Some(Growth {
                    kind,
                    amount: self.increase().amount("Increase", self.growth_unit(), cx)?,
                    cadence: self.cadence,
                }),
            };
            (
                start.map(|date| date.to_string()),
                end.map(|date| date.to_string()),
                growth,
            )
        };
        Ok(Rule {
            id: self.id.clone().unwrap_or_else(new_id),
            name,
            enabled: self.enabled,
            contribution_type: self.kind,
            amount,
            salary_basis,
            growth,
            timing,
            start_date,
            end_date,
        })
    }

    pub fn apply(&self, plan: &mut Plan, cx: &App) -> Result<(), Problem> {
        let account = plan
            .accounts
            .iter_mut()
            .find(|account| account.id == self.account_id)
            .ok_or_else(Problem::missing)?;
        if let Some(id) = &self.id {
            let rule = account
                .contributions
                .iter_mut()
                .find(|rule| rule.id == *id)
                .ok_or_else(Problem::missing)?;
            *rule = self.build(Some(rule), cx)?;
        } else {
            account.contributions.push(self.build(None, cx)?);
        }
        Ok(())
    }

    pub fn rows(&self, invalid: Option<&str>, cx: &Context<Editor>) -> Rows {
        let name = row()
            .child(self.name.render("Contribution name", Unit::Plain, invalid))
            .child(
                div().flex().items_center().h(px(33.)).child(
                    Switch::new("rule-enabled")
                        .label("Enabled")
                        .color(rgb(ACCENT))
                        .checked(self.enabled)
                        .on_change(cx.listener(|editor, value: &bool, _, cx| {
                            if let Form::Rule(fields) = &mut editor.form {
                                fields.enabled = *value;
                                editor.changed(cx);
                            }
                        })),
                ),
            );
        let kind = segments(
            "Contribution type",
            self.kind,
            &[
                (ContributionType::Flat, "rule-flat", "Fixed amount"),
                (
                    ContributionType::SalaryPercent,
                    "rule-salary",
                    "% of salary",
                ),
            ],
            |editor, value, window, cx| {
                if let Form::Rule(fields) = &mut editor.form {
                    fields.kind = value;
                    match value {
                        ContributionType::Flat => fields.dollars.focus(window, cx),
                        ContributionType::SalaryPercent => fields.share.focus(window, cx),
                    }
                }
            },
            cx,
        );
        let amount = match self.kind {
            ContributionType::Flat => self.dollars.render("Per deposit", Unit::Dollars, invalid),
            ContributionType::SalaryPercent => {
                self.share.render("Salary share", Unit::Percent, invalid)
            }
        };
        let mut rows = vec![
            ("name", name),
            ("amount", row().child(kind).child(amount.max_w(px(178.)))),
        ];
        if self.kind == ContributionType::SalaryPercent {
            let help = match (self.basis.value(cx), self.frequency) {
                (SalaryBasis::Monthly, _) | (SalaryBasis::PerContribution, Frequency::Monthly) => {
                    "Each deposit uses 1/12 of annual pay."
                }
                (SalaryBasis::Biweekly, _) => "Each deposit uses 1/26 of annual pay.",
                (SalaryBasis::Weekly, _) => "Each deposit uses 1/52 of annual pay.",
                (SalaryBasis::Daily, _) => "Each deposit uses 1/365 of annual pay.",
                _ => "Each deposit uses the full annual salary.",
            };
            rows.push((
                "basis",
                row()
                    .items_center()
                    .child(self.basis.render("salary-basis", "Salary basis"))
                    .child(div().flex_1().pt(px(20.)).child(hint(help))),
            ));
        }
        rows.push(("timing", self.timing_controls(invalid, cx)));
        if self.frequency != Frequency::Once {
            self.recurring_controls(&mut rows, invalid, cx);
        }
        rows
    }

    fn timing_controls(&self, invalid: Option<&str>, cx: &Context<Editor>) -> Div {
        let frequency = segments(
            "Frequency",
            self.frequency,
            &[
                (Frequency::Once, "rule-once", "One time"),
                (Frequency::Monthly, "rule-monthly", "Monthly"),
                (Frequency::Annual, "rule-annual", "Annual"),
            ],
            |editor, value, window, cx| {
                if let Form::Rule(fields) = &mut editor.form {
                    fields.set_frequency(value, window, cx);
                }
            },
            cx,
        );
        let timing = row().child(frequency);
        match self.frequency {
            Frequency::Once => timing.child(
                self.on
                    .render("Deposit date", Unit::Plain, invalid)
                    .max_w(px(178.)),
            ),
            Frequency::Annual => {
                timing.child(self.month.render("rule-month", "Month").max_w(px(178.)))
            }
            Frequency::Monthly => timing,
        }
    }

    fn recurring_controls(&self, rows: &mut Rows, invalid: Option<&str>, cx: &Context<Editor>) {
        let deposit = segments(
            "Day of month",
            self.deposit,
            &[
                (DepositDay::First, "day-first", "First"),
                (DepositDay::Last, "day-last", "Last"),
                (DepositDay::Specific, "day-specific", "Custom"),
            ],
            |editor, value, window, cx| {
                if let Form::Rule(fields) = &mut editor.form {
                    if value == DepositDay::Specific {
                        fields.day.focus(window, cx);
                    } else if fields.deposit == DepositDay::Specific {
                        fields.start.focus(window, cx);
                    }
                    fields.deposit = value;
                }
            },
            cx,
        );
        rows.push((
            "deposit",
            row()
                .child(deposit)
                .when(self.deposit == DepositDay::Specific, |row| {
                    row.child(
                        self.day
                            .render("Day (1–31)", Unit::Plain, invalid)
                            .max_w(px(178.)),
                    )
                }),
        ));
        let start_label = if self.growth.is_some() {
            "Start date"
        } else {
            "Start date (optional)"
        };
        rows.push((
            "bounds",
            row()
                .child(self.start.render(start_label, Unit::Plain, invalid))
                .child(self.end.render("Through (optional)", Unit::Plain, invalid)),
        ));
        let flat_label = match self.kind {
            ContributionType::Flat => "Dollars",
            ContributionType::SalaryPercent => "Percentage points",
        };
        let growth = segments(
            "Contribution growth",
            self.growth,
            &[
                (None, "growth-none", "None"),
                (Some(GrowthKind::Percent), "growth-percent", "Percent"),
                (Some(GrowthKind::Flat), "growth-flat", flat_label),
            ],
            |editor, value, window, cx| {
                if let Form::Rule(fields) = &mut editor.form {
                    let old = std::mem::replace(&mut fields.growth, value);
                    if value.is_some() {
                        fields.increase().focus(window, cx);
                        editor.scroll.scroll_to_bottom();
                    } else if old.is_some() {
                        fields.start.focus(window, cx);
                    }
                }
            },
            cx,
        );
        rows.push(("growth", row().child(growth)));
        if self.growth.is_some() {
            let cadence = segments(
                "Increase every",
                self.cadence,
                &[
                    (GrowthCadence::Annual, "increase-annual", "Year"),
                    (GrowthCadence::Monthly, "increase-monthly", "Month"),
                ],
                |editor, value, _, _| {
                    if let Form::Rule(fields) = &mut editor.form {
                        fields.cadence = value;
                    }
                },
                cx,
            );
            rows.push((
                "increase",
                row()
                    .child(
                        self.increase()
                            .render("Increase", self.growth_unit(), invalid),
                    )
                    .child(cadence),
            ));
        }
    }
}
