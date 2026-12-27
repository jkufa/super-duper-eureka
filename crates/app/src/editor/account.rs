use gpui_kit::component::{Sizable, button::Button, switch::Switch};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Window, div, px, rgb};
use retirement_core::date::CalendarDate;
use retirement_core::scenario::AccountKind;

use super::controls::{
    ACCENT, DATE, Field, MUTED, Problem, Unit, hint, labelled, percent, row, segments,
};
use super::{Editor, Form, Rows};
use crate::model::{Account, Plan, Rule, new_id};

const PRESETS: [(&str, &str, AccountKind); 5] = [
    ("preset-401k", "401(k)", AccountKind::Pretax),
    ("preset-roth", "Roth IRA", AccountKind::Roth),
    ("preset-traditional", "Traditional IRA", AccountKind::Pretax),
    ("preset-brokerage", "Brokerage", AccountKind::Taxable),
    ("preset-hsa", "HSA", AccountKind::Other),
];

pub(super) struct AccountForm {
    id: Option<String>,
    monthly: Option<Field>,
    preset_name: Option<&'static str>,
    name: Field,
    pub linked: bool,
    kind: AccountKind,
    balance: Field,
    as_of: Field,
    rate: Field,
    included: bool,
}

impl AccountForm {
    pub fn new(
        account: Option<&Account>,
        plan: &Plan,
        creating: bool,
        today: CalendarDate,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Self {
        let inherited = format!("Use plan ({}%)", percent(plan.interest.annual_rate));
        Self {
            id: account.map(|a| a.id.to_owned()),
            preset_name: None,
            monthly: creating.then(|| Field::dollars("account-monthly", None, "", window, cx)),
            name: Field::new(
                "account-name",
                account.map(|a| a.name.to_owned()).unwrap_or_default(),
                "e.g. Workplace 401(k)",
                window,
                cx,
            ),
            linked: account.is_some_and(|a| a.link.is_some()),
            kind: account.map_or(AccountKind::Pretax, |a| a.kind),
            balance: Field::dollars(
                "account-balance",
                account.map(|a| a.balance),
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
        }
    }

    pub fn conceals(&self) -> bool {
        self.balance.concealed()
    }

    pub fn creating(&self) -> bool {
        self.monthly.is_some()
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        if self.linked
            && let Some(monthly) = &self.monthly
        {
            monthly.focus(window, cx);
        } else {
            self.name.focus(window, cx);
        }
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
        let monthly = self
            .monthly
            .as_ref()
            .filter(|field| !field.text(cx).is_empty())
            .map(|field| field.amount("Monthly contribution", Unit::Dollars, cx))
            .transpose()?
            .filter(|amount| *amount > 0.)
            .map(|amount| Rule::monthly(amount, Some(today)));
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
                account.contributions.extend(monthly);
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
                contributions: monthly.into_iter().collect(),
                link: None,
            }),
        }
        Ok(())
    }

    fn presets(&self, cx: &Context<Editor>) -> gpui_kit::Div {
        row().gap(px(6.)).children(PRESETS.map(|(id, name, kind)| {
            Button::new(id)
                .small()
                .label(name)
                .accessibility_label(format!("Use {name} preset"))
                .on_click(cx.listener(move |editor, _, window, cx| {
                    if let Form::Account(fields) = &mut editor.form {
                        let current = fields.name.text(cx);
                        if current.is_empty() || fields.preset_name == Some(&current) {
                            fields.name.set(name.into(), window, cx);
                            fields.preset_name = Some(name);
                        }
                        fields.kind = kind;
                        fields.balance.focus(window, cx);
                        editor.changed(cx);
                    }
                }))
        }))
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
        let mut rows = Vec::new();
        if self.id.is_none() {
            rows.push(("presets", self.presets(cx)));
        }
        rows.extend([
            (
                "name",
                row().child(self.name.render("Account name", Unit::Plain, invalid)),
            ),
            ("kind", row().child(kind)),
            ("balance", balance),
        ]);
        if self.linked && self.monthly.is_none() {
            rows.push((
                "sync-note",
                hint("Sync this account to update its balance and date."),
            ));
        }
        if let Some(monthly) = &self.monthly {
            rows.push((
                "projection",
                row()
                    .child(monthly.render(
                        "Monthly contribution (optional)",
                        Unit::Dollars,
                        invalid,
                    ))
                    .child(
                        self.rate
                            .render("Annual return (optional)", Unit::Percent, invalid),
                    ),
            ));
            rows.push((
                "schedule",
                hint("Month-end deposits start this month. Leave the return blank to use the plan rate."),
            ));
        } else {
            rows.push((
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
            ));
        }
        rows.push((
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
        ));
        rows
    }
}
