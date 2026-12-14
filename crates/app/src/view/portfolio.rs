use super::*;
use crate::model::{Account, Rule};

impl Planner {
    pub(super) fn welcome(&self, cx: &Context<Self>) -> Div {
        let illustration = row()
            .gap(px(6.))
            .items_end()
            .justify_end()
            .h(px(126.))
            .flex_none()
            .children(
                [18., 23., 28., 34., 43., 53., 65., 80., 100., 124.]
                    .into_iter()
                    .enumerate()
                    .map(|(i, height)| {
                        div().h(px(height)).w(px(14.)).bg(rgb(if i < 6 {
                            crate::design::LINE
                        } else {
                            crate::design::ACCENT
                        }))
                    }),
            );
        let intro = col()
            .gap(px(10.))
            .flex_1()
            .max_w(px(430.))
            .child(
                label()
                    .text_color(rgb(ACCENT))
                    .child("Your retirement forecast"),
            )
            .child(
                title()
                    .text_size(px(29.))
                    .line_height(px(36.))
                    .child("Start with your balances"),
            )
            .child(div().text_color(rgb(crate::design::MUTED)).child(concat!(
                "See how contributions and growth could change your savings over time. ",
                "Add accounts individually or bring them in from Fidelity."
            )));
        let connect = action("welcome-connect", "Connect Fidelity", cx)
            .on_click(cx.listener(|this, _, _, cx| this.browse(cx)));
        let manual = Button::new("welcome-manual")
            .label("Add manually")
            .on_click(cx.listener(|this, _, w, cx| this.edit(Edit::Account(None), w, cx)));
        let hero = col()
            .bg(rgb(crate::design::PALE))
            .p(px(30.))
            .gap(px(20.))
            .child(row().justify_between().child(intro).child(illustration))
            .child(row().child(connect).child(manual));
        let sample = col()
            .flex_1()
            .child(label().child("Explore an example"))
            .child(muted().child(
                "Try a 401(k), a Roth IRA and a brokerage account without saving any changes.",
            ));
        let open = Button::new("example")
            .label("Open example")
            .on_click(cx.listener(|this, _, _, cx| this.demo(cx)));
        col()
            .gap(px(24.))
            .child(title().child("Portfolio"))
            .child(hero)
            .child(card().child(row().justify_between().child(sample).child(open)))
            .child(
                muted().child(
                    "Your plan stays on this Mac. Linking Fidelity is optional and read-only.",
                ),
            )
    }

    pub(super) fn portfolio(&self, cx: &Context<Self>) -> Div {
        let selected = self.current();
        let heading = selected.map_or_else(|| "Portfolio".to_string(), |a| a.name.to_owned());
        let subtitle = selected.map_or_else(
            || {
                let n = self.plan.accounts.iter().filter(|a| a.included).count();
                format!(
                    "{n} of {} accounts included   ·   Ends {}",
                    self.plan.accounts.len(),
                    self.plan.end_date
                )
            },
            |a| {
                format!(
                    "{}   ·   {} balance as of {}   ·   {}",
                    a.category(),
                    if a.link.is_some() {
                        "Fidelity"
                    } else {
                        "Manual"
                    },
                    a.balance_as_of,
                    if a.included {
                        "Included"
                    } else {
                        "Excluded from portfolio"
                    }
                )
            },
        );
        col()
            .gap(px(18.))
            .child(
                row()
                    .justify_between()
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(title().truncate().child(heading))
                            .child(muted().child(subtitle)),
                    )
                    .map(|header| match selected {
                        Some(a) => {
                            let id = a.id.to_owned();
                            let target = a.id.to_owned();
                            header
                                .child(Button::new("edit-account").label("Edit account").on_click(
                                    cx.listener(move |this, _, w, cx| {
                                        this.edit(Edit::Account(Some(id.to_owned())), w, cx)
                                    }),
                                ))
                                .child(
                                    action("add-rule", "Add contribution", cx)
                                        .icon(IconName::Plus)
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            this.edit(
                                                Edit::Rule {
                                                    account_id: target.to_owned(),
                                                    rule_id: None,
                                                },
                                                w,
                                                cx,
                                            )
                                        })),
                                )
                        }
                        None => header.child(
                            action("new-account", "Add account", cx)
                                .icon(IconName::Plus)
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.edit(Edit::Account(None), w, cx)
                                })),
                        ),
                    }),
            )
            .when(
                self.original.is_none() && self.plan.accounts.iter().any(|a| a.link.is_some()),
                |page| {
                    page.children(
                        self.connections
                            .warning
                            .iter()
                            .map(|s| notice(s.to_owned())),
                    )
                },
            )
            .when_some(selected, |page, a| page.child(self.rules(a, cx)))
            .children(self.forecast.iter().cloned())
            .when_some(selected, |page, a| {
                let id = a.id.to_owned();
                let unlink = id.to_owned();
                page.child(
                    row()
                        .justify_end()
                        .when(a.link.is_some(), |r| {
                            r.child(Button::new("unlink").label("Unlink Fidelity").on_click(
                                cx.listener(move |this, _, window, cx| {
                                    this.confirm(Change::Unlink(unlink.to_owned()), window, cx)
                                }),
                            ))
                        })
                        .child(
                            Button::new("delete-account")
                                .label("Remove account")
                                .ghost()
                                .text_color(rgb(crate::design::LOSS))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.confirm(Change::DeleteAccount(id.to_owned()), window, cx)
                                })),
                        ),
                )
            })
    }

    fn rules(&self, account: &Account, cx: &Context<Self>) -> Div {
        let id = account.id.to_owned();
        card()
            .gap(px(10.))
            .child(
                row()
                    .justify_between()
                    .child(label().child("Contributions"))
                    .child(
                        Button::new("include")
                            .small()
                            .label(if account.included {
                                "Exclude from portfolio"
                            } else {
                                "Include in portfolio"
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let mut plan = this.plan.clone();
                                if let Some(a) = plan.accounts.iter_mut().find(|a| a.id == id) {
                                    a.included = !a.included;
                                }
                                this.commit(plan, cx);
                            })),
                    ),
            )
            .when(!account.contributions.is_empty(), |view| {
                view.child(self.deposit_cutoff(account, cx))
            })
            .when(account.contributions.is_empty(), |view| {
                view.child(
                    muted().child(
                        "No deposits scheduled. Add a contribution to include future savings.",
                    ),
                )
            })
            .children(
                account
                    .contributions
                    .iter()
                    .map(|rule| self.rule_row(account, rule, cx)),
            )
    }

    fn deposit_cutoff(&self, account: &Account, cx: &Context<Self>) -> Div {
        let id = account.id.to_owned();
        let day = &account.balance_as_of;
        let (help, button) = if account.balance_includes_deposits {
            (
                format!("The reported balance is assumed to include deposits on {day}."),
                "Count separately",
            )
        } else {
            (
                format!("Deposits on {day} are added to the reported balance."),
                "Already included",
            )
        };
        row()
            .justify_between()
            .child(muted().flex_1().child(help))
            .child(
                Button::new("deposit-cutoff")
                    .small()
                    .label(button)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mut plan = this.plan.clone();
                        if let Some(a) = plan.accounts.iter_mut().find(|a| a.id == id) {
                            a.balance_includes_deposits = !a.balance_includes_deposits;
                        }
                        this.commit(plan, cx);
                    })),
            )
    }

    fn rule_row(&self, account: &Account, rule: &Rule, cx: &Context<Self>) -> Div {
        let account_id = account.id.to_owned();
        let id = rule.id.to_owned();
        let remove = id.to_owned();
        let toggle = id.to_owned();
        row()
            .border_t_1()
            .border_color(rgb(LINE))
            .pt(px(10.))
            .child(
                col()
                    .gap(px(1.))
                    .flex_1()
                    .min_w_0()
                    .child(label().truncate().child(rule.name.to_owned()))
                    .child(muted().child(rule.description())),
            )
            .child(
                Button::new(SharedString::from(format!("toggle-{id}")))
                    .small()
                    .ghost()
                    .label(if rule.enabled { "Pause" } else { "Resume" })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mut plan = this.plan.clone();
                        if let Some(r) = plan
                            .accounts
                            .iter_mut()
                            .flat_map(|a| &mut a.contributions)
                            .find(|r| r.id == toggle)
                        {
                            r.enabled = !r.enabled;
                        }
                        this.commit(plan, cx);
                    })),
            )
            .child(
                Button::new(SharedString::from(format!("edit-{id}")))
                    .small()
                    .label("Edit")
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.edit(
                            Edit::Rule {
                                account_id: account_id.to_owned(),
                                rule_id: Some(id.to_owned()),
                            },
                            w,
                            cx,
                        )
                    })),
            )
            .child(
                Button::new(SharedString::from(format!("delete-{remove}")))
                    .small()
                    .ghost()
                    .label("Delete")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm(Change::DeleteRule(remove.to_owned()), window, cx)
                    })),
            )
    }
}
