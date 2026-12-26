use gpui_kit::component::{button::Button, switch::Switch};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Focusable, Role, TestSupportExt, Window, div, px, rgb};
use retirement_core::date::CalendarDate;
use retirement_core::scenario::{
    ContributionType, Frequency, GrowthCadence, GrowthKind, Placement, Salary, SalaryBasis,
};

use super::controls::{ACCENT, Choice, DATE, Field, Picker, Problem, Unit, hint, row, segments};
use super::{Editor, Form, Rows};
use crate::amounts::Amounts;
use crate::model::{Growth, Plan, Rule, Timing, basis_label, new_id};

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
    salary: Option<Salary>,
    saved_basis: Option<(Frequency, Option<SalaryBasis>)>,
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
        let frequency = rule.map_or(Frequency::Monthly, |rule| rule.timing.frequency());
        let (day, placement) = match rule.map(|rule| &rule.timing) {
            Some(Timing::Annual { day, placement, .. } | Timing::Monthly { day, placement }) => {
                (*day, *placement)
            }
            Some(_) => (None, None),
            None => (None, Some(Placement::End)),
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
                .map(|r| r.amount)
        };
        let saved_basis = rule
            .filter(|r| r.contribution_type == ContributionType::SalaryPercent)
            .map(|r| (frequency, r.salary_basis));
        let growth = rule.and_then(|r| r.growth.as_ref());
        let amount_for = |kind: GrowthKind, base: Option<ContributionType>| {
            growth
                .filter(|g| {
                    g.kind == kind
                        && base.is_none_or(|k| rule.is_some_and(|r| r.contribution_type == k))
                })
                .map(|g| g.amount)
        };
        let text = |amount: Option<f64>| amount.map(|n| n.to_string()).unwrap_or_default();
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
            dollars: Field::dollars(
                "rule-dollars",
                amount(ContributionType::Flat),
                "",
                window,
                cx,
            ),
            share: Field::new(
                "rule-share",
                text(amount(ContributionType::SalaryPercent)),
                "0",
                window,
                cx,
            ),
            salary: plan.salary.validated(),
            saved_basis,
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
            dollars_growth: Field::dollars(
                "rule-increase",
                amount_for(GrowthKind::Flat, Some(ContributionType::Flat)),
                "",
                window,
                cx,
            ),
            points_growth: Field::new(
                "rule-increase",
                text(amount_for(
                    GrowthKind::Flat,
                    Some(ContributionType::SalaryPercent),
                )),
                "0",
                window,
                cx,
            ),
            percent_growth: Field::new(
                "rule-increase",
                text(amount_for(GrowthKind::Percent, None)),
                "0",
                window,
                cx,
            ),
            cadence: growth.map_or(GrowthCadence::Annual, |g| g.cadence),
        })
    }

    pub fn conceals(&self) -> bool {
        self.dollars.concealed() || self.dollars_growth.concealed()
    }

    fn set_frequency(&mut self, frequency: Frequency, window: &mut Window, cx: &mut App) {
        if self.frequency != frequency {
            match frequency {
                Frequency::Once => self.on.focus(window, cx),
                Frequency::Weekly
                | Frequency::Biweekly
                | Frequency::Semimonthly
                | Frequency::Monthly => self.start.focus(window, cx),
                Frequency::Annual => self.month.state.focus_handle(cx).focus(window, cx),
            }
        }
        self.frequency = frequency;
    }

    fn timing(&self, original: Option<&Rule>, cx: &App) -> Result<Timing, Problem> {
        match self.frequency {
            Frequency::Once => {
                return Ok(Timing::OneTime {
                    on: self.on.date("the deposit date", cx)?.to_string(),
                });
            }
            Frequency::Weekly => return Ok(Timing::Weekly {}),
            Frequency::Biweekly => return Ok(Timing::Biweekly {}),
            Frequency::Semimonthly => return Ok(Timing::Semimonthly {}),
            Frequency::Monthly | Frequency::Annual => {}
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
                (share, self.salary_basis())
            }
        };
        let timing = self.timing(original, cx)?;
        let (start_date, end_date, growth) = if self.frequency == Frequency::Once {
            (None, None, None)
        } else {
            let start = self.start.optional_date("the start date", cx)?;
            if start.is_none() && matches!(self.frequency, Frequency::Weekly | Frequency::Biweekly)
            {
                return Err(self
                    .start
                    .invalid("Enter the first payday to set the schedule."));
            }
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
        rows.push(("timing", self.timing_controls(cx)));
        if self.kind == ContributionType::SalaryPercent {
            rows.push(("preview", self.preview(cx)));
        }
        match self.frequency {
            Frequency::Once => rows.push((
                "on",
                row().child(self.on.render("Deposit date", Unit::Plain, invalid)),
            )),
            Frequency::Annual => rows.push((
                "month",
                row().child(self.month.render("rule-month", "Month")),
            )),
            Frequency::Semimonthly => rows.push((
                "paydays",
                hint("Deposits on the 15th and the last day of each month."),
            )),
            _ => {}
        }
        if self.frequency != Frequency::Once {
            self.recurring_controls(&mut rows, invalid, cx);
        }
        rows
    }

    fn salary_basis(&self) -> Option<SalaryBasis> {
        match self.saved_basis {
            Some((frequency, original)) if frequency == self.frequency => original,
            _ if self.frequency == Frequency::Once => Some(SalaryBasis::Annual),
            _ => Some(SalaryBasis::PerContribution),
        }
    }

    fn preview(&self, cx: &Context<Editor>) -> Div {
        let basis = self
            .salary_basis()
            .unwrap_or(self.frequency.default_basis());
        let text = self.preview_text(basis, cx);
        let mut preview = div().flex().flex_col().gap(px(5.));
        if !basis.matches_frequency(self.frequency) {
            let message = format!("Each saved deposit uses {}.", basis_label(basis));
            preview = preview.child(
                row()
                    .items_center()
                    .justify_between()
                    .child(
                        hint(message.clone())
                            .id("saved-basis")
                            .test_support()
                            .role(Role::Label)
                            .aria_label(message),
                    )
                    .child(
                        Button::new("match-frequency")
                            .label("Match frequency")
                            .on_click(cx.listener(|editor, _, _, cx| {
                                if let Form::Rule(fields) = &mut editor.form {
                                    fields.saved_basis = None;
                                    editor.changed(cx);
                                }
                            })),
                    ),
            );
        }
        preview.child(
            div()
                .id("salary-preview")
                .test_support()
                .role(Role::Label)
                .aria_label(text.clone())
                .child(text),
        )
    }

    fn preview_text(&self, basis: SalaryBasis, cx: &App) -> String {
        let Some(salary) = self.salary else {
            return "Check your salary settings in Plan assumptions to preview deposits.".into();
        };
        if salary.annual_base() == 0. {
            return "Set your salary in Plan assumptions to see deposit amounts.".into();
        }
        let Ok(share) = self.share.amount("Salary share", Unit::Percent, cx) else {
            return "Enter a salary share to see deposit amounts.".into();
        };
        let Some((deposit, annual)) = salary.contribution_preview(share, basis, self.frequency)
        else {
            return "Amount too large to preview.".into();
        };
        let amounts = Amounts::of(cx);
        let amount = amounts.cents(deposit);
        match self.frequency {
            Frequency::Once => format!("{amount} once at base salary"),
            Frequency::Annual => format!("{amount} per year at base salary"),
            _ => format!(
                "{amount} per deposit · {} per year ({} deposits at base salary)",
                amounts.cents(annual),
                self.frequency.periods()
            ),
        }
    }

    fn timing_controls(&self, cx: &Context<Editor>) -> Div {
        let frequency = segments(
            "Frequency",
            self.frequency,
            &[
                (Frequency::Once, "rule-once", "One time"),
                (Frequency::Weekly, "rule-weekly", "Weekly"),
                (Frequency::Biweekly, "rule-biweekly", "Biweekly"),
                (Frequency::Semimonthly, "rule-semimonthly", "Twice/mo"),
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
        row().child(frequency)
    }

    fn recurring_controls(&self, rows: &mut Rows, invalid: Option<&str>, cx: &Context<Editor>) {
        if matches!(self.frequency, Frequency::Annual | Frequency::Monthly) {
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
        }
        let start_label = if matches!(self.frequency, Frequency::Weekly | Frequency::Biweekly) {
            "First payday"
        } else if self.growth.is_some() {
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
