use super::*;
use crate::model::{Account, Rule};

impl Planner {
    pub(super) fn portfolio(&self, cx: &Context<Self>) -> Div {
        let selected = self.current();
        let heading = selected.map_or_else(|| "Portfolio".to_string(), |a| a.name.to_owned());
        let subtitle = selected.map_or_else(
            || {
                let n = self.plan.accounts.iter().filter(|a| a.included).count();
                format!("{n} of {} accounts included", self.plan.accounts.len())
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
            .gap(px(24.))
            .child(
                page_header()
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .map(|group| {
                                if selected.is_some() {
                                    group.flex_col().gap(px(2.))
                                } else {
                                    group.items_center().gap(px(16.))
                                }
                            })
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
                            .map(|s| notice("sync-warning", s.to_owned())),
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
        col()
            .gap(px(10.))
            .pb(px(16.))
            .border_b_1()
            .border_color(rgb(LINE))
            .child(
                row()
                    .justify_between()
                    .child(label().text_size(px(16.)).child("Contributions"))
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
        let description = rule.description(Amounts::of(cx));
        let verb = if rule.enabled { "Pause" } else { "Resume" };
        row()
            .bg(rgb(crate::design::CANVAS))
            .px(px(14.))
            .py(px(10.))
            .child(
                col()
                    .gap(px(1.))
                    .flex_1()
                    .min_w_0()
                    .child(label().truncate().child(rule.name.to_owned()))
                    .child(muted().child(description.clone())),
            )
            .child(
                Button::new(SharedString::from(format!("toggle-{id}")))
                    .small()
                    .ghost()
                    .icon(if rule.enabled {
                        IconName::Pause
                    } else {
                        IconName::Play
                    })
                    .label(verb)
                    .accessibility_label(format!("{verb} {}, {description}", rule.name))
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
                    .accessibility_label(format!("Edit {}, {description}", rule.name))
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
                    .accessibility_label(format!("Delete {}, {description}", rule.name))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm(Change::DeleteRule(remove.to_owned()), window, cx)
                    })),
            )
    }
}
