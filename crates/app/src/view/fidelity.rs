use super::*;
use crate::model::{category, suggested_kind};
use gpui_kit::component::input::Input;
use retirement_sync::RemoteAccount;

fn information(id: &'static str, text: &'static str) -> impl IntoElement {
    muted()
        .id(id)
        .role(gpui_kit::Role::Label)
        .aria_label(text)
        .child(text)
}

impl Planner {
    pub(super) fn fidelity(&self, cx: &Context<Self>) -> Div {
        let sync = &self.connections;
        let back = Button::new("done")
            .label("Back to portfolio")
            .on_click(cx.listener(|this, _, _, cx| this.select(None, cx)));
        let about = card()
            .child(label().child("About your balances"))
            .child(information("balance-refresh", concat!(
                "Balances refresh on launch and every six hours while open. Fidelity data can lag by ",
                "up to 24 hours. Dates show when SnapTrade fetched each balance."
            )))
            .child(information("balance-eligibility", concat!(
                "Only read-only USD investment balances are imported. Future contributions stay ",
                "under your control. NetBenefits requires a Fidelity retail account."
            )));
        col()
            .gap(px(18.))
            .child(
                page_header()
                    .child(title().child("Fidelity connection"))
                    .child(back),
            )
            .children(
                sync.warning
                    .iter()
                    .map(|message| notice("sync-warning", message.to_owned())),
            )
            .when(!sync.status.is_empty(), |page| {
                page.child(
                    muted()
                        .id("sync-status")
                        .role(gpui_kit::Role::Status)
                        .aria_label(sync.status.to_owned())
                        .child(sync.status.to_owned()),
                )
            })
            .child(if sync.saved && !sync.replace {
                self.accounts(cx)
            } else {
                self.key_form(cx)
            })
            .child(about)
    }

    fn accounts(&self, cx: &Context<Self>) -> Div {
        let sync = &self.connections;
        let busy = sync.request.is_some();
        let refresh = Button::new("refresh")
            .icon(IconName::RefreshCw)
            .label("Refresh accounts")
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| this.start_sync(cx)));
        let connect = action("open-portal", "Connect Fidelity", cx)
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| this.connect(None, cx)));
        let change = Button::new("replace")
            .label("Change key")
            .disabled(busy)
            .on_click(cx.listener(|this, _, _, cx| {
                this.connections.replace = true;
                cx.notify();
            }));
        let remove = Button::new("forget")
            .ghost()
            .label("Remove key")
            .disabled(busy)
            .on_click(
                cx.listener(|this, _, window, cx| this.confirm(Change::RemoveKey, window, cx)),
            );
        let repairs = sync.report.repairs.iter().map(|repair| {
            let choice = repair.clone();
            Button::new(SharedString::from(format!("repair-{}", repair.id())))
                .disabled(busy)
                .label(format!("Reconnect {}", repair.name))
                .on_click(cx.listener(move |this, _, _, cx| this.connect(Some(choice.clone()), cx)))
        });
        let unavailable = sync.report.unavailable.iter().map(|r| {
            notice(
                format!("unavailable-{}", r.id),
                format!("{} · {}", r.name, r.reason),
            )
        });
        let linked = sync
            .report
            .available
            .iter()
            .filter(|r| self.plan.linked(r).is_some());
        let listing = card()
            .child(
                row()
                    .justify_between()
                    .child(label().child("Fidelity accounts"))
                    .child(row().child(refresh).child(connect)),
            )
            .children(repairs)
            .when(self.suggestions().next().is_some(), |listing| {
                listing.child(self.import_options(cx))
            })
            .children(self.suggestions().map(|r| self.remote(r, cx)))
            .children(linked.map(|r| self.remote(r, cx)))
            .children(unavailable);
        col().gap(px(15.)).child(listing).child(
            row()
                .justify_between()
                .child(muted().child("Personal key saved in macOS Keychain"))
                .child(row().child(change).child(remove)),
        )
    }

    fn import_options(&self, cx: &Context<Self>) -> Div {
        let rate = crate::forecast::percent(self.plan.interest.annual_rate);
        let details = col()
            .flex_1()
            .min_w_0()
            .child(label().child("Ready to add"))
            .child(muted().child(format!(
                "Plan return {rate} · Customize to add monthly contributions."
            )));
        let options =
            row()
                .justify_between()
                .child(details)
                .when_some(self.batch_size(), |row, count| {
                    row.child(
                        Button::new("import-all")
                            .label(format!("Add all {count} accounts"))
                            .flex_none()
                            .disabled(self.connections.request.is_some())
                            .on_click(cx.listener(|this, _, _, cx| this.add_all(cx))),
                    )
                });
        col().child(options)
            .when(self.plan.accounts.iter().any(|a| a.link.is_none()), |panel| {
                panel.child(information(
                    "link-instructions",
                    "Already entered a balance? Link existing to keep its settings and contributions.",
                ))
            })
            .when(self.connections.report.available.iter().any(|a| a.fingerprint.is_none()), |panel| {
                panel.child(information(
                    "check-duplicates",
                    "Check for duplicates across logins. Fidelity didn’t identify every account uniquely.",
                ))
            })
    }

    fn key_form(&self, cx: &Context<Self>) -> Div {
        let sync = &self.connections;
        let busy = sync.request.is_some();
        let dashboard = Button::new("dashboard")
            .label("Open SnapTrade dashboard")
            .on_click(|_, _, cx| cx.open_url("https://dashboard.snaptrade.com/"));
        let instructions = Button::new("instructions")
            .label("How to get a key")
            .ghost()
            .on_click(|_, _, cx| cx.open_url("https://docs.snaptrade.com/docs/personal-api-key"));
        let save = action("save-key", "Verify and save key", cx)
            .disabled(busy)
            .on_click(cx.listener(|this, _, w, cx| this.authenticate(w, cx)));
        let cancel = Button::new("cancel-replace")
            .label("Cancel")
            .disabled(busy)
            .on_click(cx.listener(|this, _, window, cx| {
                this.reset_inputs(window, cx);
                this.connections.replace = false;
                cx.notify();
            }));
        let client = Input::new(&sync.client)
            .id("client-id")
            .aria_label("Client ID")
            .disabled(busy);
        let secret = Input::new(&sync.key)
            .id("consumer-key")
            .aria_label("Consumer key")
            .disabled(busy);
        card()
            .child(
                label()
                    .text_size(px(18.))
                    .child("Set up SnapTrade Personal"),
            )
            .child(information(
                "key-instructions",
                concat!(
                    "Use your own Personal API key. Your key stays in macOS Keychain. ",
                    "You’ll sign in to Fidelity in your browser."
                ),
            ))
            .child(row().child(dashboard).child(instructions))
            .child(
                col()
                    .max_w(px(540.))
                    .child(label().child("Client ID"))
                    .child(client),
            )
            .child(
                col()
                    .max_w(px(540.))
                    .child(label().child("Consumer key"))
                    .child(secret),
            )
            .child(row().child(save).when(sync.saved, |r| r.child(cancel)))
    }

    fn remote(&self, remote: &RemoteAccount, cx: &Context<Self>) -> Div {
        let amounts = Amounts::of(cx);
        let description = format!(
            "{}, {}, fetched {}",
            remote.name,
            amounts.dollars(remote.balance),
            remote.as_of
        );
        let id = remote.id.to_owned();
        let mapping = id.to_owned();

        let local = self.plan.linked(remote);
        let disabled = self.connections.request.is_some();
        col()
            .gap(px(12.))
            .border_t_1()
            .border_color(rgb(LINE))
            .pt(px(15.))
            .child(
                row()
                    .justify_between()
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .child(label().truncate().child(remote.name.to_owned()))
                            .when(local.is_none(), |details| {
                                details.child(muted().child(format!(
                                    "Suggested type · {}",
                                    category(suggested_kind(remote))
                                )))
                            })
                            .child(muted().child(format!(
                                "{}   ·   Fetched {}",
                                amounts.dollars(remote.balance),
                                remote.as_of
                            ))),
                    )
                    .map(|r| {
                        if let Some(a) = local {
                            let target = a.id.to_owned();
                            if a.remote_id() != Some(&id) {
                                return r.child(
                                    Button::new(SharedString::from(format!("relink-{id}")))
                                        .label(format!("Relink {}", a.name))
                                        .accessibility_label(format!(
                                            "Relink {} to {description}",
                                            a.name
                                        ))
                                        .disabled(disabled)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.confirm(
                                                Change::Attach {
                                                    remote: id.to_owned(),
                                                    local: target.to_owned(),
                                                },
                                                window,
                                                cx,
                                            )
                                        })),
                                );
                            }
                            r.child(
                                Button::new(SharedString::from(format!("view-{id}")))
                                    .label("View linked account")
                                    .accessibility_label(format!(
                                        "View linked account, {description}"
                                    ))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.select(Some(target.to_owned()), cx)
                                    })),
                            )
                        } else {
                            let customize = id.to_owned();
                            r.when(self.plan.accounts.iter().any(|a| a.link.is_none()), |r| {
                                r.child(
                                    Button::new(SharedString::from(format!("map-{id}")))
                                        .label("Link existing")
                                        .accessibility_label(format!(
                                            "Link existing, {description}"
                                        ))
                                        .disabled(disabled)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.connections.mapping = Some(mapping.to_owned());
                                            cx.notify();
                                        })),
                                )
                            })
                            .child(
                                Button::new(SharedString::from(format!("customize-{id}")))
                                    .label("Customize")
                                    .accessibility_label(format!("Customize {description}"))
                                    .disabled(disabled)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.customize(&customize, window, cx);
                                    })),
                            )
                            .child(
                                action(
                                    SharedString::from(format!("import-{id}")),
                                    "Add to plan",
                                    cx,
                                )
                                .accessibility_label(format!("Add to plan, {description}"))
                                .disabled(disabled)
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.attach(&id, None, cx)),
                                ),
                            )
                        }
                    }),
            )
            .when(
                local.is_none() && self.connections.mapping.as_ref() == Some(&remote.id),
                |panel| {
                    panel.children(self.plan.accounts.iter().filter(|a| a.link.is_none()).map(
                        |a| {
                            let local = a.id.to_owned();
                            let remote = remote.id.to_owned();
                            Button::new(SharedString::from(format!("link-{remote}-{local}")))
                                .disabled(disabled)
                                .label(format!(
                                    "Link to {} · {}",
                                    a.name,
                                    amounts.dollars(a.balance)
                                ))
                                .accessibility_label(format!(
                                    "Link {description} to {}, {}",
                                    a.name,
                                    amounts.dollars(a.balance)
                                ))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.confirm(
                                        Change::Attach {
                                            remote: remote.to_owned(),
                                            local: local.to_owned(),
                                        },
                                        window,
                                        cx,
                                    )
                                }))
                        },
                    ))
                },
            )
    }
}
