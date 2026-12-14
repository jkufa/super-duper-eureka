use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Window, div, px, rgb};
use retirement_core::date::CalendarDate;
use retirement_core::scenario::AccountKind;

use super::controls::{
    ACCENT, DATE, Field, MUTED, Problem, Unit, hint, labelled, percent, row, segments,
};
use super::{Editor, Form, Rows};
use crate::model::{Account, Plan, new_id};

pub(super) struct AccountForm {
    pub id: Option<String>,
    pub name: Field,
    pub linked: bool,
    kind: AccountKind,
    balance: Field,
    as_of: Field,
    rate: Field,
    included: bool,
}

impl AccountForm {
    pub fn new(
        id: Option<String>,
        plan: &Plan,
        today: CalendarDate,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Option<Self> {
        let account = match &id {
            Some(id) => Some(plan.accounts.iter().find(|account| account.id == *id)?),
            None => None,
        };
        let inherited = format!("Use plan ({}%)", percent(plan.interest.annual_rate));
        Some(Self {
            id,
            name: Field::new(
                "account-name",
                account.map(|a| a.name.to_owned()).unwrap_or_default(),
                "e.g. Workplace 401(k)",
                window,
                cx,
            ),
            linked: account.is_some_and(|a| a.link.is_some()),
            kind: account.map_or(AccountKind::Pretax, |a| a.kind),
            balance: Field::new(
                "account-balance",
                account.map_or(0., |a| a.balance).to_string(),
                "0",
                window,
                cx,
            ),
            as_of: Field::new(
                "account-as-of",
                account.map_or_else(|| today.to_string(), |a| a.balance_as_of.to_owned()),
                DATE,
                window,
                cx,
            ),
            rate: Field::new(
                "account-rate",
                account
                    .and_then(|a| a.annual_rate)
                    .map(percent)
                    .unwrap_or_default(),
                inherited,
                window,
                cx,
            ),
            included: account.is_none_or(|a| a.included),
        })
    }

    pub fn apply(&self, plan: &mut Plan, today: CalendarDate, cx: &App) -> Result<(), Problem> {
        let name = self.name.required("an account name", cx)?;
        let target = match &self.id {
            Some(id) => Some(
                plan.accounts
                    .iter_mut()
                    .find(|a| a.id == *id)
                    .ok_or_else(Problem::missing)?,
            ),
            None => None,
        };
        let (balance, balance_as_of) = match &target {
            Some(account) if account.link.is_some() => {
                (account.balance, account.balance_as_of.to_owned())
            }
            _ => {
                let balance = self.balance.amount("Balance", Unit::Dollars, cx)?;
                let date = self.as_of.date("the balance date", cx)?;
                if date > today {
                    return Err(self
                        .as_of
                        .invalid(format!("The balance date can’t be after {today}.")));
                }
                (balance, date.to_string())
            }
        };
        let annual_rate = if self.rate.text(cx).is_empty() {
            None
        } else {
            let rate = self.rate.rate("Annual return", cx)?;
            if rate - plan.interest.variance <= -1. {
                return Err(self
                    .rate
                    .invalid("Annual return minus the plan’s variance must stay above −100%."));
            }
            Some(rate)
        };
        match target {
            Some(account) => {
                account.name = name;
                account.kind = self.kind;
                account.included = self.included;
                if account.link.is_none() && account.balance_as_of != balance_as_of {
                    account.balance_includes_deposits = false;
                }
                account.balance = balance;
                account.balance_as_of = balance_as_of;
                account.annual_rate = annual_rate;
            }
            None => plan.accounts.push(Account {
                balance_includes_deposits: false,
                id: new_id(),
                name,
                kind: self.kind,
                included: self.included,
                balance,
                balance_as_of,
                annual_rate,
                contributions: vec![],
                link: None,
            }),
        }
        Ok(())
    }

    pub fn rows(&self, invalid: Option<&str>, cx: &Context<Editor>) -> Rows {
        let kind = segments(
            "Account type",
            self.kind,
            &[
                (AccountKind::Pretax, "account-pretax", "Pre-tax"),
                (AccountKind::Roth, "account-roth", "Roth"),
                (AccountKind::Taxable, "account-taxable", "Taxable"),
                (AccountKind::Other, "account-other", "Other"),
            ],
            |editor, value, _, _| {
                if let Form::Account(fields) = &mut editor.form {
                    fields.kind = value;
                }
            },
            cx,
        );
        let balance = if self.linked {
            let locked = |field: &Field, label, prefix| {
                labelled(
                    label,
                    field
                        .input(label, invalid)
                        .readonly(true)
                        .bg(rgb(crate::design::CANVAS))
                        .text_color(rgb(MUTED))
                        .when(prefix, |input| input.prefix("$")),
                )
            };
            row()
                .child(locked(&self.balance, "Linked balance", true))
                .child(locked(&self.as_of, "As of", false))
        } else {
            row()
                .child(self.balance.render("Balance", Unit::Dollars, invalid))
                .child(self.as_of.render("As of", Unit::Plain, invalid))
        };
        let mut rows = vec![
            (
                "name",
                row().child(self.name.render("Account name", Unit::Plain, invalid)),
            ),
            ("kind", row().child(kind)),
            ("balance", balance),
        ];
        if self.linked {
            rows.push((
                "sync-note",
                hint("Sync this account to update its balance and date."),
            ));
        }
        rows.extend([
            (
                "return",
                row()
                    .items_center()
                    .child(
                        self.rate
                            .render("Annual return (optional)", Unit::Percent, invalid),
                    )
                    .child(
                        div()
                            .flex_1()
                            .pt(px(20.))
                            .child(hint("Leave blank to follow the plan’s default return.")),
                    ),
            ),
            (
                "included",
                row()
                    .items_center()
                    .justify_between()
                    .mt(px(6.))
                    .child("Include in plan totals")
                    .child(
                        Switch::new("account-included")
                            .accessibility_label("Include in plan totals")
                            .color(rgb(ACCENT))
                            .checked(self.included)
                            .on_change(cx.listener(|editor, value: &bool, _, cx| {
                                if let Form::Account(fields) = &mut editor.form {
                                    fields.included = *value;
                                    editor.changed(cx);
                                }
                            })),
                    ),
            ),
        ]);
        rows
    }
}
