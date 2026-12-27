mod account;
mod assumptions;
mod controls;
mod rule;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use gpui_kit::component::FocusTrapElement;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::input::{Enter, Escape};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Div, EventEmitter, FocusHandle, FontWeight, KeyDownEvent, Role, ScrollHandle,
    Subscription, TestSupportExt, Window, div, px, rgb,
};
use retirement_core::date::CalendarDate;

use crate::model::Plan;
use account::AccountForm;
use assumptions::Assumptions;
use controls::{ACCENT, INK, LINE, MUTED, Problem, hint, row};
use rule::RuleForm;

pub enum Edit {
    Assumptions,
    Account(Option<String>),
    Import(retirement_sync::RemoteAccount),
    Rule {
        account_id: String,
        rule_id: Option<String>,
    },
}

pub enum EditorEvent {
    Save(Box<Plan>),
    Cancel,
}

enum Form {
    Assumptions(Box<Assumptions>),
    Account(Box<AccountForm>),
    Rule(Box<RuleForm>),
    Missing,
}

impl Form {
    fn conceals(&self) -> bool {
        match self {
            Self::Assumptions(fields) => fields.conceals(),
            Self::Account(fields) => fields.conceals(),
            Self::Rule(fields) => fields.conceals(),
            Self::Missing => false,
        }
    }
}

type Rows = Vec<(&'static str, Div)>;

pub struct Editor {
    original: Plan,
    today: CalendarDate,
    form: Form,
    problem: Option<Problem>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    row_focus: HashMap<&'static str, (FocusHandle, Subscription)>,
    row_order: Vec<&'static str>,
}

impl EventEmitter<EditorEvent> for Editor {}

impl Editor {
    pub fn new(
        edit: Edit,
        plan: &Plan,
        today: CalendarDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut original = plan.clone();
        let form = match edit {
            Edit::Assumptions => {
                Form::Assumptions(Box::new(Assumptions::new(plan, today, window, cx)))
            }
            Edit::Account(None) => Form::Account(Box::new(AccountForm::new(
                None, plan, true, today, window, cx,
            ))),
            Edit::Account(Some(id)) => plan
                .accounts
                .iter()
                .find(|account| account.id == id)
                .map_or(Form::Missing, |account| {
                    Form::Account(Box::new(AccountForm::new(
                        Some(account),
                        plan,
                        false,
                        today,
                        window,
                        cx,
                    )))
                }),
            Edit::Import(remote) => original
                .attach(&remote, None)
                .ok()
                .and_then(|()| original.accounts.last())
                .map_or(Form::Missing, |account| {
                    Form::Account(Box::new(AccountForm::new(
                        Some(account),
                        plan,
                        true,
                        today,
                        window,
                        cx,
                    )))
                }),
            Edit::Rule {
                account_id,
                rule_id,
            } => RuleForm::new(account_id, rule_id, plan, today, window, cx)
                .map(Box::new)
                .map_or(Form::Missing, Form::Rule),
        };
        let focus = cx.focus_handle();
        match &form {
            Form::Assumptions(fields) => fields.horizon().focus(window, cx),
            Form::Account(fields) => fields.focus(window, cx),
            Form::Rule(fields) => fields.name.focus(window, cx),
            Form::Missing => focus.focus(window, cx),
        }
        Self {
            original,
            today,
            form,
            problem: None,
            focus,
            scroll: ScrollHandle::new(),
            row_focus: HashMap::new(),
            row_order: Vec::new(),
        }
    }

    fn candidate(&self, cx: &App) -> Result<Box<Plan>, Problem> {
        let mut plan = Box::new(self.original.clone());
        match &self.form {
            Form::Assumptions(fields) => fields.apply(&mut plan, self.today, cx)?,
            Form::Account(fields) => fields.apply(&mut plan, self.today, cx)?,
            Form::Rule(fields) => fields.apply(&mut plan, cx)?,
            Form::Missing => return Err(Problem::missing()),
        }
        plan.scenario(self.today).map_err(Problem::general)?;
        Ok(plan)
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.candidate(cx) {
            Ok(plan) => cx.emit(EditorEvent::Save(plan)),
            Err(problem) => {
                if let Some(field) = &problem.field {
                    field.focus(window, cx);
                }
                self.problem = Some(problem);
                cx.notify();
            }
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.problem = None;
        cx.notify();
    }

    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let invalid = self
            .problem
            .as_ref()
            .and_then(|problem| problem.field.as_ref())
            .map(|field| field.id);
        let mut rows = match &self.form {
            Form::Assumptions(fields) => fields.rows(invalid, self.today, cx),
            Form::Account(fields) => fields.rows(invalid, cx),
            Form::Rule(fields) => fields.rows(invalid, cx),
            Form::Missing => vec![("missing-item", div().child(Problem::missing().message))],
        };
        if self.form.conceals() {
            rows.insert(
                0,
                (
                    "hidden-amounts",
                    hint("Saved amounts are hidden. To view or edit them, turn off Obfuscate mode in Settings."),
                ),
            );
        }
        let row_padding = if rows.len() >= 8 { px(4.) } else { px(7.) };
        self.row_order = rows.iter().map(|(id, _)| *id).collect();
        div()
            .id("editor-body")
            .flex()
            .flex_col()
            .min_h_0()
            .py(px(8.))
            .px(px(24.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows.into_iter().map(|(id, content)| {
                let (focus, _) = self.row_focus.entry(id).or_insert_with(|| {
                    let handle = cx.focus_handle();
                    let reveal = cx.on_focus_in(&handle, window, move |editor, _, cx| {
                        if let Some(index) = editor.row_order.iter().position(|row| *row == id) {
                            editor.scroll.scroll_to_item(index);
                            cx.notify();
                        }
                    });
                    (handle, reveal)
                });
                content
                    .id(id)
                    .track_focus(focus)
                    .py(row_padding)
                    .flex_shrink_0()
            }))
            .vertical_scrollbar(&self.scroll)
    }

    fn footer(&self, action: &'static str, cx: &Context<Self>) -> Div {
        let primary = ButtonCustomVariant::new(cx)
            .foreground(rgb(crate::design::ON_ACCENT).into())
            .hover(rgb(crate::design::HOVER).into())
            .active(rgb(crate::design::PRESSED).into());
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(12.))
            .border_t_1()
            .border_color(rgb(LINE))
            .px(px(24.))
            .py(px(14.))
            .when_some(self.problem.as_ref(), |footer, problem| {
                footer.child(
                    div()
                        .id("editor-error")
                        .test_support()
                        .role(Role::Alert)
                        .aria_label(problem.message.clone())
                        .text_color(rgb(crate::design::LOSS))
                        .child(problem.message.clone()),
                )
            })
            .child(
                row()
                    .justify_end()
                    .gap(px(10.))
                    .child(
                        Button::new("editor-cancel")
                            .label("Cancel")
                            .px(px(16.))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(EditorEvent::Cancel))),
                    )
                    .when(!matches!(self.form, Form::Missing), |buttons| {
                        buttons.child(
                            Button::new("editor-save")
                                .label(action)
                                .custom(primary)
                                .bg(rgb(ACCENT))
                                .px(px(16.))
                                .on_click(
                                    cx.listener(|editor, _, window, cx| editor.save(window, cx)),
                                ),
                        )
                    }),
            )
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, action) = match &self.form {
            Form::Assumptions(_) => ("Plan assumptions", "Save changes"),
            Form::Account(fields) if fields.creating() && fields.linked => {
                ("Add Fidelity account", "Add to plan")
            }
            Form::Account(fields) if fields.creating() => ("Add account", "Add account"),
            Form::Account(fields) if fields.linked => ("Edit linked account", "Save changes"),
            Form::Account(_) => ("Edit account", "Save changes"),
            Form::Rule(fields) if fields.id.is_none() => ("Add contribution", "Add contribution"),
            Form::Rule(_) => ("Edit contribution", "Save changes"),
            Form::Missing => ("Item unavailable", ""),
        };
        let viewport = window.viewport_size();
        div()
            .id("editor-panel")
            .test_support()
            .role(Role::Dialog)
            .aria_label(title)
            .a11y_synthetic_children(|tree| tree.parent_node().set_modal())
            .occlude()
            .flex()
            .flex_col()
            .w(px(564.).min(viewport.width - px(32.)))
            .max_h(px(680.).min(viewport.height - px(48.)))
            .bg(rgb(crate::design::PAPER))
            .text_color(rgb(INK))
            .text_size(px(13.))
            .line_height(px(18.))
            .on_action(cx.listener(|editor, _: &Enter, window, cx| editor.save(window, cx)))
            .on_action(cx.listener(|_, _: &Escape, _, cx| cx.emit(EditorEvent::Cancel)))
            .on_key_down(cx.listener(|editor, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => cx.emit(EditorEvent::Cancel),
                    "enter" if editor.focus.is_focused(window) => editor.save(window, cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .gap(px(3.))
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .px(px(24.))
                    .py(px(16.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(21.))
                            .line_height(px(28.))
                            .child(title),
                    )
                    .when_some(
                        match &self.form {
                            Form::Rule(fields) => Some(&fields.account_name),
                            _ => None,
                        },
                        |header, name| {
                            header
                                .child(div().truncate().text_color(rgb(MUTED)).child(name.clone()))
                        },
                    ),
            )
            .child(self.body(window, cx))
            .child(self.footer(action, cx))
            .focus_trap("plan-editor", &self.focus)
    }
}
