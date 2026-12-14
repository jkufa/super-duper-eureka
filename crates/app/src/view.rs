mod fidelity;
mod portfolio;

use crate::{
    editor::Edit,
    forecast::{account_color, money},
    planner::{Change, Overlay, Planner},
};
use gpui_kit::component::{
    Disableable, FocusTrapElement, IconName, Sizable,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    scroll::ScrollableElement,
};
use gpui_kit::{
    App, Context, Div, ElementId, FontWeight, SharedString, TestSupportExt, Window, div,
    prelude::*, px, rgb, rgba,
};

const INK: u32 = 0x182331;
const MUTED: u32 = 0x657284;
const LINE: u32 = 0xe3e8ee;
const TEAL: u32 = 0x007963;
const BG: u32 = 0xf6f7f9;
const WHITE: u32 = 0xffffff;
const WARN: u32 = 0x9b4a1c;

fn row() -> Div {
    div().flex().items_center().gap(px(10.))
}
fn col() -> Div {
    div().flex().flex_col().gap(px(6.))
}
fn muted() -> Div {
    div()
        .text_color(rgb(MUTED))
        .text_size(px(13.))
        .line_height(px(19.))
}
fn label() -> Div {
    div()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(FontWeight::SEMIBOLD)
}
fn card() -> Div {
    col()
        .flex_none()
        .p(px(22.))
        .gap(px(16.))
        .bg(rgb(WHITE))
        .border_1()
        .border_color(rgb(LINE))
        .rounded(px(12.))
}
fn title() -> Div {
    div()
        .text_size(px(26.))
        .line_height(px(33.))
        .font_weight(FontWeight::SEMIBOLD)
}
fn notice(text: impl Into<SharedString>) -> Div {
    div()
        .bg(rgb(0xfff3e6))
        .text_color(rgb(WARN))
        .rounded(px(8.))
        .p(px(12.))
        .child(text.into())
}
fn action(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Button {
    Button::new(id)
        .label(text)
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(rgb(WHITE).into())
                .hover(rgb(0x006a56).into())
                .active(rgb(0x005744).into()),
        )
        .bg(rgb(TEAL))
        .rounded(px(7.))
        .px(px(14.))
}
fn brand() -> Div {
    row()
        .gap(px(3.))
        .items_end()
        .justify_center()
        .w(px(32.))
        .h(px(32.))
        .pb(px(7.))
        .rounded(px(9.))
        .bg(rgb(TEAL))
        .children([8., 13., 18.].map(|h| div().rounded(px(2.)).w(px(4.)).h(px(h)).bg(rgb(WHITE))))
}

impl Planner {
    fn sidebar(&self, cx: &Context<Self>) -> Div {
        let overview = self.selected.is_none() && !self.show_connections;
        col()
            .flex_none()
            .h_full()
            .w(px(242.))
            .bg(rgb(WHITE))
            .border_r_1()
            .border_color(rgb(LINE))
            .px(px(14.))
            .py(px(22.))
            .gap(px(15.))
            .child(
                row()
                    .px(px(5.))
                    .child(brand())
                    .child(label().text_size(px(16.)).child("Retirement plan")),
            )
            .child(
                Button::new("portfolio")
                    .w_full()
                    .justify_start()
                    .label("Portfolio")
                    .ghost()
                    .when(overview, |b| b.bg(rgb(0xe4f5ef)).text_color(rgb(TEAL)))
                    .on_click(cx.listener(|this, _, _, cx| this.select(None, cx))),
            )
            .child(
                row()
                    .px(px(7.))
                    .justify_between()
                    .child(muted().font_weight(FontWeight::SEMIBOLD).child("Accounts"))
                    .child(
                        Button::new("add-account")
                            .small()
                            .ghost()
                            .icon(IconName::Plus)
                            .label("Add")
                            .on_click(
                                cx.listener(|this, _, w, cx| this.edit(Edit::Account(None), w, cx)),
                            ),
                    ),
            )
            .child(
                col()
                    .id("accounts")
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .gap(px(4.))
                    .when(self.plan.accounts.is_empty(), |list| {
                        list.child(muted().px(px(7.)).child("No accounts yet"))
                    })
                    .children(self.plan.accounts.iter().enumerate().map(|(i, a)| {
                        let id = a.id.to_owned();
                        let selected =
                            self.selected.as_ref() == Some(&id) && !self.show_connections;
                        let state = if !a.included {
                            "Excluded"
                        } else if a.balance_as_of != self.date.to_string() {
                            "Estimated"
                        } else if a.link.is_some() {
                            "Fidelity"
                        } else {
                            a.category()
                        };
                        Button::new(SharedString::from(format!("select-{id}")))
                            .ghost()
                            .h(px(59.))
                            .w_full()
                            .justify_start()
                            .when(selected, |b| b.bg(rgb(0xe4f5ef)))
                            .child(
                                row()
                                    .w_full()
                                    .gap(px(9.))
                                    .child(div().flex_none().w(px(9.)).h(px(9.)).rounded_full().bg(
                                        rgb(if a.included {
                                            account_color(i)
                                        } else {
                                            0xb0b8c1
                                        }),
                                    ))
                                    .child(
                                        col()
                                            .gap(px(2.))
                                            .flex_1()
                                            .min_w_0()
                                            .child(
                                                label()
                                                    .truncate()
                                                    .text_color(rgb(if selected {
                                                        TEAL
                                                    } else {
                                                        INK
                                                    }))
                                                    .child(a.name.to_owned()),
                                            )
                                            .child(
                                                row()
                                                    .justify_between()
                                                    .child(muted().child(money(a.balance)))
                                                    .child(muted().text_size(px(11.)).child(state)),
                                            ),
                                    ),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select(Some(id.to_owned()), cx)
                            }))
                    })),
            )
            .child(
                col()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .pt(px(15.))
                    .gap(px(10.))
                    .child(
                        row()
                            .justify_between()
                            .child(muted().child("Annual return"))
                            .child(
                                label().child(format!(
                                    "{:.2}%",
                                    self.plan.interest.annual_rate * 100.
                                )),
                            ),
                    )
                    .child(
                        row()
                            .justify_between()
                            .child(muted().child("End date"))
                            .child(label().child(self.plan.end_date.to_owned())),
                    )
                    .child(
                        Button::new("assumptions")
                            .label("Edit assumptions")
                            .w_full()
                            .on_click(
                                cx.listener(|this, _, w, cx| this.edit(Edit::Assumptions, w, cx)),
                            ),
                    ),
            )
            .when(self.original.is_none(), |side| {
                side.child(
                    Button::new("fidelity")
                        .w_full()
                        .ghost()
                        .justify_start()
                        .label(if self.connections.warning.is_some() {
                            "Fidelity · Needs attention"
                        } else {
                            "Fidelity connection"
                        })
                        .when(self.show_connections, |b| {
                            b.bg(rgb(0xe4f5ef)).text_color(rgb(TEAL))
                        })
                        .on_click(cx.listener(|this, _, _, cx| this.browse(cx))),
                )
            })
    }

    fn confirmation(
        &self,
        change: &Change,
        focus: &gpui_kit::FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let (heading, message, button) = change.prompt();
        let change = change.clone();
        card()
            .occlude()
            .w(px(436.))
            .shadow_xl()
            .on_key_down(cx.listener(|this, event: &gpui_kit::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    this.overlay = None;
                    this.apply_pending(cx);
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(label().text_size(px(18.)).child(heading))
            .child(muted().child(message))
            .child(
                row()
                    .justify_end()
                    .child(Button::new("cancel").label("Cancel").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.overlay = None;
                            this.apply_pending(cx);
                            cx.notify();
                        },
                    )))
                    .child(
                        Button::new("confirm")
                            .label(button)
                            .danger()
                            .on_click(cx.listener(move |this, _, _, cx| this.change(&change, cx))),
                    ),
            )
            .focus_trap("confirmation", focus)
    }

    fn content(&self, cx: &Context<Self>) -> Div {
        col()
            .w_full()
            .px(px(28.))
            .py(px(24.))
            .gap(px(18.))
            .when(self.original.is_some(), |page| {
                page.child(
                    row()
                        .justify_between()
                        .p(px(12.))
                        .rounded(px(9.))
                        .bg(rgb(0xdff4ee))
                        .child(
                            label()
                                .text_color(rgb(TEAL))
                                .child("Example plan · Changes won’t be saved"),
                        )
                        .child(
                            Button::new("exit-example")
                                .label("Exit example")
                                .on_click(cx.listener(|this, _, _, cx| this.demo(cx))),
                        ),
                )
            })
            .when(self.overlay.is_none(), |page| {
                page.children(self.error.iter().map(|e| notice(e.to_owned())))
            })
            .map(|page| {
                if self.show_connections {
                    page.child(self.fidelity(cx))
                } else if self.plan.accounts.is_empty() && self.original.is_none() {
                    page.child(self.welcome(cx))
                } else {
                    page.child(self.portfolio(cx))
                }
            })
    }
}

impl Render for Planner {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base = div()
            .relative()
            .size_full()
            .flex()
            .bg(rgb(BG))
            .text_color(rgb(INK))
            .text_size(px(14.))
            .line_height(px(20.));
        if let Some(message) = &self.fatal {
            return base.items_center().justify_center().child(
                card()
                    .w(px(500.))
                    .child(title().child("Couldn’t open your plan"))
                    .child(notice(message.to_owned())),
            );
        }
        base.child(self.sidebar(cx))
            .child(
                div()
                    .id("page")
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(self.content(cx))
                    .vertical_scrollbar(&self.scroll),
            )
            .when_some(self.overlay.as_ref(), |base, overlay| {
                let body = match overlay {
                    Overlay::Editor(editor, _subscription) => editor.clone().into_any_element(),
                    Overlay::Confirm(change, focus) => {
                        self.confirmation(change, focus, cx).into_any_element()
                    }
                };
                base.child(
                    col()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .items_center()
                        .justify_center()
                        .bg(rgba(0x11213266))
                        .children(
                            self.error
                                .iter()
                                .map(|e| notice(e.to_owned()).max_w(px(520.))),
                        )
                        .child(body),
                )
            })
            .when(self.saving.is_some(), |base| {
                base.child(div().absolute().inset_0().occlude())
            })
    }
}
