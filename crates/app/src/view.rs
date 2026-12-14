use crate::design::{ACCENT, INK, LINE, MUTED, PAPER, SELECTED, WARN};
use crate::design::{ChooseDesign, Print, Studio, VERMILION, mosaic};
use gpui_kit::component::menu::DropdownMenu;
mod fidelity;
mod portfolio;
mod welcome;

use crate::{
    editor::Edit,
    forecast::money,
    planner::{Change, Overlay, Planner},
};
use gpui_kit::component::{
    Disableable, FocusTrapElement, Icon, IconName, Sizable,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    scroll::ScrollableElement,
};
use gpui_kit::{
    App, Context, Div, ElementId, FontWeight, SharedString, TestSupportExt, Window, div,
    prelude::*, px, rgb, rgba,
};

const GUTTER: f32 = 32.;
const HEADER_HEIGHT: f32 = 72.;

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
        .bg(rgb(PAPER))
        .border_1()
        .border_color(rgb(LINE))
}
fn title() -> Div {
    div()
        .text_size(px(20.))
        .line_height(px(26.))
        .font_weight(FontWeight::SEMIBOLD)
}
fn notice(id: impl Into<ElementId>, text: impl Into<SharedString>) -> gpui_kit::Stateful<Div> {
    let text = text.into();
    div()
        .id(id)
        .role(gpui_kit::Role::Alert)
        .aria_label(text.clone())
        .bg(rgb(crate::design::WARNING_BG))
        .text_color(rgb(WARN))
        .p(px(12.))
        .child(text)
}
fn action(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Button {
    Button::new(id)
        .label(text)
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(rgb(crate::design::ON_ACCENT).into())
                .hover(rgb(crate::design::HOVER).into())
                .active(rgb(crate::design::PRESSED).into()),
        )
        .bg(rgb(ACCENT))
        .px(px(14.))
}

fn page_header() -> Div {
    row()
        .justify_between()
        .min_h(px(HEADER_HEIGHT))
        .py(px(10.))
        .mx(px(-GUTTER))
        .px(px(GUTTER))
        .border_b_1()
        .border_color(rgb(LINE))
}

fn brand(studio: Studio) -> Div {
    let mark = match studio {
        Studio::Mosaic => mosaic::tile(INK,mosaic::Motif::Rotor).size(px(26.)).into_any_element(),
        Studio::Cadence => Icon::default()
                .data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M0 22 9 2H12L3 22ZM5 22 14 2H18L9 22ZM11 22 20 2H24L15 22Z"/></svg>"#)
                .text_color(rgb(VERMILION)).size(px(24.)).into_any_element(),
        _ => Icon::default()
                .data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M0 22V14L6 10V22ZM9 22V10L15 6V22ZM18 22V6L24 2V22Z"/></svg>"#)
                .size(px(24.)).into_any_element(),
    };
    row()
        .h(px(HEADER_HEIGHT))
        .flex_none()
        .px(px(22.))
        .border_b_1()
        .border_color(rgb(LINE))
        .child(mark)
        .child(label().text_size(px(16.)).child("Retirement Planner"))
}

fn navigation(id: &'static str, icon: IconName, text: &'static str, selected: bool) -> Button {
    Button::new(id)
        .ghost()
        .accessibility_label(text)
        .w_full()
        .h(px(36.))
        .when(selected, |b| b.bg(rgb(SELECTED)))
        .child(
            row()
                .w_full()
                .child(Icon::new(icon).size(px(16.)))
                .child(div().truncate().font_weight(FontWeight::MEDIUM).child(text)),
        )
}

impl Planner {
    fn design_picker(&self, cx: &Context<Self>) -> Div {
        let studio = self.studio;
        let picker = Button::new("design-picker")
            .small()
            .ghost()
            .accessibility_label(format!("Design, {}", studio.name()))
            .child(
                row()
                    .gap(px(6.))
                    .child(label().child(studio.name()))
                    .child(Icon::new(IconName::ChevronDown).size(px(13.))),
            )
            .dropdown_menu_with_anchor(gpui_kit::Anchor::BottomLeft, move |menu, _, _| {
                Studio::ALL
                    .into_iter()
                    .fold(menu.min_w(px(180.)), |menu, design| {
                        menu.menu_with_check(
                            design.name(),
                            design == studio,
                            Box::new(ChooseDesign(design)),
                        )
                    })
            });
        let step = |id, title: &'static str, icon, delta| {
            let next = studio.adjacent(delta);
            Button::new(id)
                .small()
                .ghost()
                .icon(icon)
                .accessibility_label(format!("{title}, {}", next.name()))
                .tooltip(title)
                .on_click(cx.listener(move |app, _, _, cx| app.choose_design(next, cx)))
        };
        row()
            .border_t_1()
            .border_color(rgb(LINE))
            .px(px(16.))
            .h(px(50.))
            .flex_none()
            .gap(px(4.))
            .child(muted().pl(px(4.)).child("Design"))
            .child(picker)
            .child(div().flex_1())
            .child(step(
                "previous-design",
                "Previous design",
                IconName::ChevronLeft,
                -1,
            ))
            .child(step(
                "next-design",
                "Next design",
                IconName::ChevronRight,
                1,
            ))
    }

    fn sidebar(&self, cx: &Context<Self>) -> Div {
        let prints = Print::accounts(self.plan.accounts.iter().map(|a| a.included));
        let overview = self.selected.is_none() && !self.show_connections;
        col()
            .flex_none()
            .h_full()
            .w(px(248.))
            .bg(rgb(PAPER))
            .border_r_1()
            .border_color(rgb(LINE))
            .gap(px(0.))
            .child(brand(self.studio))
            .child(
                col().p(px(12.)).child(
                    navigation(
                        "portfolio",
                        IconName::LayoutDashboard,
                        "Portfolio",
                        overview,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.select(None, cx))),
                ),
            )
            .child(
                row()
                    .pl(px(22.))
                    .pr(px(14.))
                    .pt(px(10.))
                    .pb(px(6.))
                    .justify_between()
                    .child(muted().font_weight(FontWeight::MEDIUM).child("Accounts"))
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
                    .px(px(12.))
                    .gap(px(2.))
                    .when(self.plan.accounts.is_empty(), |list| {
                        list.child(muted().px(px(10.)).child("No accounts yet"))
                    })
                    .children(self.plan.accounts.iter().zip(prints).enumerate().map(
                        |(i, (a, print))| {
                            let id = a.id.to_owned();
                            let balance = money(a.balance);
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
                                .accessibility_label(format!("{}, {state}, {balance}", a.name))
                                .h(px(54.))
                                .w_full()
                                .when(selected, |b| b.bg(rgb(SELECTED)))
                                .child(
                                    row()
                                        .w_full()
                                        .items_start()
                                        .gap(px(9.))
                                        .child(match self.studio {
                                            Studio::Cadence => print
                                                .swatch()
                                                .w(px(14.))
                                                .mt(px(4.))
                                                .when(!a.included, |mark| mark.opacity(0.4)),
                                            Studio::Mosaic => mosaic::swatch(
                                                if a.included {
                                                    self.studio.color(i)
                                                } else {
                                                    0xb0b0b0
                                                },
                                                16.,
                                            )
                                            .mt(px(2.)),
                                            _ => div().flex_none().mt(px(6.)).size(px(8.)).bg(rgb(
                                                if a.included {
                                                    self.studio.color(i)
                                                } else {
                                                    0xb0b0b0
                                                },
                                            )),
                                        })
                                        .child(
                                            col()
                                                .gap(px(1.))
                                                .flex_1()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .truncate()
                                                        .text_size(px(13.))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .child(a.name.to_owned()),
                                                )
                                                .child(muted().text_size(px(12.)).child(state)),
                                        )
                                        .child(div().text_size(px(13.)).child(balance)),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.select(Some(id.to_owned()), cx)
                                }))
                        },
                    )),
            )
            .when(self.original.is_some(), |side| {
                side.child(
                    col()
                        .mx(px(16.))
                        .mb(px(20.))
                        .p(px(14.))
                        .gap(px(3.))
                        .bg(rgb(crate::design::CANVAS))
                        .border_1()
                        .border_color(rgb(LINE))
                        .child(
                            row()
                                .gap(px(7.))
                                .child(Icon::new(IconName::BookOpen).size(px(15.)))
                                .child(label().child("Example plan")),
                        )
                        .child(muted().child("Changes won’t be saved."))
                        .child(
                            div().mt(px(8.)).child(
                                Button::new("exit-example")
                                    .small()
                                    .label("Exit example")
                                    .on_click(cx.listener(|this, _, _, cx| this.demo(cx))),
                            ),
                        ),
                )
            })
            .child(
                col()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .p(px(20.))
                    .gap(px(10.))
                    .child(
                        row()
                            .justify_between()
                            .child(muted().child("Annual return"))
                            .child(
                                label().font_weight(FontWeight::MEDIUM).child(format!(
                                    "{:.2}%",
                                    self.plan.interest.annual_rate * 100.
                                )),
                            ),
                    )
                    .child(
                        row()
                            .justify_between()
                            .child(muted().child("End date"))
                            .child(
                                label()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(self.plan.end_date.to_owned()),
                            ),
                    )
                    .child(
                        div().mt(px(6.)).child(
                            Button::new("assumptions")
                                .icon(IconName::Settings2)
                                .label("Edit assumptions")
                                .w_full()
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.edit(Edit::Assumptions, w, cx)
                                })),
                        ),
                    )
                    .when(self.original.is_none(), |side| {
                        side.child(
                            navigation(
                                "fidelity",
                                IconName::Building2,
                                if self.connections.warning.is_some() {
                                    "Fidelity · Needs attention"
                                } else {
                                    "Fidelity connection"
                                },
                                self.show_connections,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.browse(cx))),
                        )
                    }),
            )
            .child(self.design_picker(cx))
    }

    fn confirmation(
        &self,
        change: &Change,
        focus: &gpui_kit::FocusHandle,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let (heading, message, button) = change.prompt();
        let message = if let Change::Attach { remote, local } = change
            && let Some(source) = self
                .connections
                .report
                .available
                .iter()
                .find(|a| a.id == *remote)
            && let Some(target) = self.plan.accounts.iter().find(|a| a.id == *local)
        {
            format!(
                "Replace {} ({} on {}) with {} ({} fetched {})? Your contribution rules, account name and return assumptions stay the same.",
                target.name,
                money(target.balance),
                target.balance_as_of,
                source.name,
                money(source.balance),
                source.as_of
            )
        } else {
            message.to_owned()
        };
        let change = change.clone();
        card()
            .id("confirmation-message")
            .role(gpui_kit::Role::AlertDialog)
            .aria_label(heading)
            .aria_description(message.clone())
            .a11y_synthetic_children(|tree| tree.parent_node().set_modal())
            .occlude()
            .w(px(436.))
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

    fn content(&self, window: &Window, cx: &Context<Self>) -> Div {
        col()
            .w_full()
            .px(px(GUTTER))
            .pb(px(32.))
            .gap(px(18.))
            .when(self.overlay.is_none(), |page| {
                page.children(
                    self.error
                        .iter()
                        .map(|e| notice("plan-error", e.to_owned())),
                )
            })
            .map(|page| {
                if self.show_connections {
                    page.child(self.fidelity(cx))
                } else if self.plan.accounts.is_empty() && self.original.is_none() {
                    page.child(self.welcome(window, cx))
                } else {
                    page.child(self.portfolio(cx))
                }
            })
    }
}

impl Render for Planner {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base = div()
            .relative()
            .size_full()
            .flex()
            .bg(rgb(PAPER))
            .text_color(rgb(INK))
            .text_size(px(14.))
            .line_height(px(20.));
        if let Some(message) = &self.fatal {
            return base.items_center().justify_center().child(
                card()
                    .w(px(500.))
                    .child(title().child("Couldn’t open your plan"))
                    .child(notice("fatal-error", message.to_owned())),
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
                    .child(self.content(window, cx))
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
                        .bg(rgba(0x00000055))
                        .children(
                            self.error
                                .iter()
                                .map(|e| notice("plan-error", e.to_owned()).max_w(px(520.))),
                        )
                        .child(body),
                )
            })
            .when(self.saving.is_some(), |base| {
                base.child(div().absolute().inset_0().occlude())
            })
    }
}
