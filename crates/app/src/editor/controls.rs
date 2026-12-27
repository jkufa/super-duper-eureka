pub(super) use crate::design::{ACCENT, INK, LINE, MUTED};
use gpui_kit::component::{
    IndexPath,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    searchable_list::SearchableListItem,
    select::{Select, SelectEvent, SelectState},
};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Div, Entity, Focusable, FontWeight, IntoElement, RenderOnce, SharedString,
    Subscription, Window, div, px, rgb,
};
use retirement_core::date::CalendarDate;

use std::{cell::Cell, rc::Rc};

use super::Editor;
use crate::amounts::{Amounts, HIDDEN};

pub(super) const DATE: &str = "YYYY-MM-DD";

#[derive(Clone, Copy)]
pub(super) enum Unit {
    Plain,
    Dollars,
    Percent,
    Points,
}

pub(super) struct Problem {
    pub field: Option<Target>,
    pub message: String,
}

impl Problem {
    pub fn general(message: String) -> Self {
        Self {
            field: None,
            message,
        }
    }

    pub fn missing() -> Self {
        Self::general("This item is no longer in the plan. Close the editor and try again.".into())
    }
}

/// The input a problem points at.
#[derive(Clone)]
pub(super) struct Target {
    pub id: &'static str,
    state: Entity<InputState>,
}

impl Target {
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }
}

enum Privacy {
    Shown,
    /// The saved amount. The input only ever holds the placeholder dots.
    Saved(String),
    /// The input holds what was typed. The cover stands in for it while it isn't focused.
    Typed {
        blank: &'static str,
        edited: Rc<Cell<bool>>,
        cover: Entity<InputState>,
        _events: [Subscription; 2],
    },
}

pub(super) struct Field {
    target: Target,
    privacy: Privacy,
    _changes: Subscription,
}

#[derive(IntoElement)]
struct Covered {
    state: Entity<InputState>,
    blank: &'static str,
    edited: bool,
    input: Input,
    cover: Input,
}

impl RenderOnce for Covered {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let editing = window.is_window_active() && state.focus_handle(cx).is_focused(window);
        let value = state.value();
        let typed = self.edited || value != self.blank;
        if editing || !typed || value.is_empty() {
            self.input
        } else {
            self.cover
        }
    }
}

impl Field {
    pub fn new(
        id: &'static str,
        value: impl Into<SharedString>,
        hint: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Self {
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(value)
                .placeholder(hint)
        });
        let changes = cx.subscribe(&state, |editor, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                editor.changed(cx);
            }
        });
        Self {
            target: Target { id, state },
            privacy: Privacy::Shown,
            _changes: changes,
        }
    }

    pub fn dollars(
        id: &'static str,
        saved: Option<f64>,
        blank: &'static str,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Self {
        match (saved, Amounts::of(cx)) {
            (Some(amount), Amounts::Hidden) => Self {
                privacy: Privacy::Saved(amount.to_string()),
                ..Self::new(id, HIDDEN, "0", window, cx)
            },
            (Some(amount), Amounts::Shown) => Self::new(id, amount.to_string(), "0", window, cx),
            (None, Amounts::Hidden) => {
                let field = Self::new(id, blank, "0", window, cx);
                let cover = cx.new(|cx| InputState::new(window, cx).default_value(HIDDEN));
                let input = field.target.state.clone();
                let reveal = cx.subscribe_in(&cover, window, move |_, _, event, window, cx| {
                    if matches!(event, InputEvent::Focus) {
                        input.update(cx, |input, cx| input.focus(window, cx));
                    }
                });
                let edited = Rc::new(Cell::new(false));
                let typed = Rc::clone(&edited);
                let edits = cx.subscribe(&field.target.state, move |_, _, event, _| {
                    if matches!(event, InputEvent::Change) {
                        typed.set(true);
                    }
                });
                Self {
                    privacy: Privacy::Typed {
                        blank,
                        edited,
                        cover,
                        _events: [reveal, edits],
                    },
                    ..field
                }
            }
            (None, Amounts::Shown) => Self::new(id, blank, "0", window, cx),
        }
    }

    pub fn concealed(&self) -> bool {
        matches!(self.privacy, Privacy::Saved(_))
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.target.focus(window, cx);
    }

    pub fn set(&self, text: String, window: &mut Window, cx: &mut App) {
        self.target
            .state
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    pub fn text(&self, cx: &App) -> String {
        match &self.privacy {
            Privacy::Saved(amount) => amount.to_owned(),
            Privacy::Shown | Privacy::Typed { .. } => {
                self.target.state.read(cx).value().trim().to_owned()
            }
        }
    }

    pub fn invalid(&self, message: impl Into<String>) -> Problem {
        Problem {
            field: Some(self.target.clone()),
            message: message.into(),
        }
    }

    pub fn required(&self, label: &str, cx: &App) -> Result<String, Problem> {
        let text = self.text(cx);
        if text.is_empty() {
            return Err(self.invalid(format!("Enter {label}.")));
        }
        Ok(text)
    }

    pub fn date(&self, label: &str, cx: &App) -> Result<CalendarDate, Problem> {
        CalendarDate::parse(&self.text(cx))
            .ok_or_else(|| self.invalid(format!("Enter {label} as a valid YYYY-MM-DD date.")))
    }

    pub fn optional_date(&self, label: &str, cx: &App) -> Result<Option<CalendarDate>, Problem> {
        (!self.text(cx).is_empty())
            .then(|| self.date(label, cx))
            .transpose()
    }

    pub fn amount(&self, label: &str, unit: Unit, cx: &App) -> Result<f64, Problem> {
        let text = self.text(cx);
        let number = match unit {
            Unit::Dollars => text.strip_prefix('$'),
            Unit::Percent => text.strip_suffix('%'),
            Unit::Points => text.strip_suffix("pts"),
            Unit::Plain => None,
        }
        .unwrap_or(&text);
        decimal(number, false)
            .filter(|value| *value >= 0.)
            .ok_or_else(|| self.invalid(format!("{label} must be zero or more.")))
    }

    pub fn rate(&self, label: &str, cx: &App) -> Result<f64, Problem> {
        let text = self.text(cx);
        decimal(text.strip_suffix('%').unwrap_or(&text), true)
            .filter(|rate| *rate > -1.)
            .ok_or_else(|| self.invalid(format!("{label} must be a percentage above −100%.")))
    }

    pub fn input(&self, label: &'static str, invalid: Option<&str>) -> Input {
        self.styled(&self.target.state, label, invalid)
    }

    fn styled(
        &self,
        state: &Entity<InputState>,
        label: &'static str,
        invalid: Option<&str>,
    ) -> Input {
        let id = self.target.id;
        Input::new(state)
            .id(id)
            .accessibility_id(id)
            .aria_label(label)
            .h(px(33.))
            .text_size(px(14.))
            .when(self.concealed(), |input| {
                input
                    .readonly(true)
                    .bg(rgb(crate::design::CANVAS))
                    .text_color(rgb(MUTED))
            })
            .when(invalid == Some(id), |input| {
                input
                    .focus_bordered(false)
                    .border_color(rgb(crate::design::LOSS))
            })
    }

    pub fn render(&self, label: &'static str, unit: Unit, invalid: Option<&str>) -> Div {
        let symbol =
            |text: &'static str| div().text_size(px(13.)).text_color(rgb(MUTED)).child(text);
        let with_unit = |input: Input| match unit {
            Unit::Plain => input,
            Unit::Dollars => input.prefix(symbol("$")),
            Unit::Percent => input.suffix(symbol("%")),
            Unit::Points => input.suffix(symbol("pts")),
        };
        let input = with_unit(self.input(label, invalid));
        match &self.privacy {
            Privacy::Shown | Privacy::Saved(_) => labelled(label, input),
            Privacy::Typed {
                blank,
                edited,
                cover,
                ..
            } => labelled(
                label,
                Covered {
                    state: self.target.state.clone(),
                    blank,
                    edited: edited.get(),
                    input,
                    cover: with_unit(self.styled(cover, label, invalid)).readonly(true),
                },
            ),
        }
    }
}

fn decimal(text: &str, fractional_rate: bool) -> Option<f64> {
    let text = text.trim();
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(fraction) {
        return None;
    }
    if let Some((first, rest)) = whole.split_once(',') {
        if !(1..=3).contains(&first.len())
            || !digits(first)
            || !rest
                .split(',')
                .all(|group| group.len() == 3 && digits(group))
        {
            return None;
        }
    } else if !digits(whole) {
        return None;
    }
    let mut number = text.replace(',', "");
    if fractional_rate {
        number.push_str("e-2");
    }
    number.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// A decimal point shift preserves the exact round trip of the stored rate.
pub(super) fn percent(rate: f64) -> String {
    let number = rate.abs().to_string();
    let (whole, fraction) = number.split_once('.').unwrap_or((&number, ""));
    let fraction = format!("{fraction:0<2}");
    let integer = format!("{whole}{}", &fraction[..2]);
    let integer = integer.trim_start_matches('0');
    let sign = if rate.is_sign_negative() { "-" } else { "" };
    let whole = if integer.is_empty() { "0" } else { integer };
    match &fraction[2..] {
        "" => format!("{sign}{whole}"),
        rest => format!("{sign}{whole}.{rest}"),
    }
}

pub(super) fn row() -> Div {
    div().flex().items_end().gap(px(14.))
}

pub(super) fn labelled(label: &'static str, control: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(5.))
        .child(div().font_weight(FontWeight::MEDIUM).child(label))
        .child(control)
}

pub(super) fn hint(text: impl Into<SharedString>) -> Div {
    div()
        .text_color(rgb(MUTED))
        .text_size(px(12.))
        .line_height(px(17.))
        .child(text.into())
}

pub(super) fn section(title: &'static str) -> Div {
    div().border_t_1().border_color(rgb(LINE)).mt(px(5.)).child(
        div()
            .pt(px(6.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(15.))
            .child(title),
    )
}

pub(super) fn segments<T: Copy + PartialEq + 'static>(
    label: &'static str,
    current: T,
    options: &[(T, &'static str, &'static str)],
    change: impl Fn(&mut Editor, T, &mut Window, &mut App) + Copy + 'static,
    cx: &Context<Editor>,
) -> Div {
    let buttons = div()
        .flex()
        .h(px(33.))
        .gap(px(1.))
        .border_1()
        .border_color(rgb(LINE))
        .bg(rgb(LINE))
        .children(options.iter().map(|&(value, id, text)| {
            Button::new(id)
                .label(text)
                .accessibility_label(format!("{label}, {text}"))
                .toggled(current == value)
                .ghost()
                .flex_1()
                .min_w_0()
                .px(px(3.))
                .h_full()
                .bg(rgb(crate::design::PAPER))
                .text_color(rgb(MUTED))
                .when(current == value, |button| {
                    button
                        .border_1()
                        .border_color(rgb(ACCENT))
                        .bg(rgb(crate::design::PALE))
                        .text_color(rgb(ACCENT))
                })
                .on_click(cx.listener(move |editor, _, window, cx| {
                    change(editor, value, window, cx);
                    editor.changed(cx);
                }))
        }));
    labelled(label, buttons)
}

#[derive(Clone)]
struct Month {
    /// 1 for January to 12 for December.
    number: u8,
    name: &'static str,
}

const MONTHS: [Month; 12] = [
    Month::new(1, "January"),
    Month::new(2, "February"),
    Month::new(3, "March"),
    Month::new(4, "April"),
    Month::new(5, "May"),
    Month::new(6, "June"),
    Month::new(7, "July"),
    Month::new(8, "August"),
    Month::new(9, "September"),
    Month::new(10, "October"),
    Month::new(11, "November"),
    Month::new(12, "December"),
];

impl Month {
    const fn new(number: u8, name: &'static str) -> Self {
        Self { number, name }
    }
}

impl SearchableListItem for Month {
    type Value = u8;

    fn title(&self) -> SharedString {
        self.name.into()
    }

    fn value(&self) -> &u8 {
        &self.number
    }
}

pub(super) struct MonthPicker {
    state: Entity<SelectState<Vec<Month>>>,
    initial: u8,
    _changes: Subscription,
}

impl MonthPicker {
    pub fn new(initial: u8, window: &mut Window, cx: &mut Context<Editor>) -> Self {
        let selected = MONTHS
            .iter()
            .position(|month| month.number == initial)
            .map(IndexPath::new);
        let state = cx.new(|cx| SelectState::new(MONTHS.to_vec(), selected, window, cx));
        let changes = cx.subscribe(&state, |editor, _, _: &SelectEvent<Vec<Month>>, cx| {
            editor.changed(cx);
        });
        Self {
            state,
            initial,
            _changes: changes,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.state.focus_handle(cx).focus(window, cx);
    }

    pub fn value(&self, cx: &App) -> u8 {
        self.state
            .read(cx)
            .selected_value()
            .copied()
            .unwrap_or(self.initial)
    }

    pub fn render(&self, id: &'static str, label: &'static str) -> Div {
        labelled(
            label,
            Select::new(&self.state)
                .id(id)
                .accessibility_label(label)
                .menu_max_h(px(220.))
                .h(px(33.)),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::{Field, HIDDEN, Unit, decimal, percent};
    use crate::{
        amounts::Amounts,
        editor::{Edit, Editor},
        model::Plan,
    };
    use gpui_kit::{
        Context, Entity, EntityInputHandler, TestAppContext, Window, div, prelude::*,
        test::TestWindowExt,
    };

    struct Fields {
        _editor: Entity<Editor>,
        balance: Field,
        name: Field,
    }

    impl Render for Fields {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(self.balance.render("Balance", Unit::Dollars, None))
                .child(self.name.render("Name", Unit::Plain, None))
        }
    }

    #[gpui_kit::test]
    fn an_unfinished_composition_hides_after_leaving_the_field(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::design::init(cx);
            cx.set_global(Amounts::Hidden);
        });
        let (fields, cx) = cx.add_window_view(|window, cx| {
            let today = crate::planner::today();
            let edit = Edit::Account(None);
            let editor = cx.new(|cx| Editor::new(edit, &Plan::empty(today), today, window, cx));
            let (balance, name) = editor.update(cx, |_, cx| {
                (
                    Field::dollars("balance", None, "0", window, cx),
                    Field::new("name", "", "", window, cx),
                )
            });
            Fields {
                _editor: editor,
                balance,
                name,
            }
        });
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let balance = fields.read_with(cx, |fields, _| fields.balance.target.state.clone());
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click("balance", cx);
            balance.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "83917", None, window, cx);
            });
            window.render_frame(cx);
            assert!(window.find("balance").value().unwrap().contains("83917"));
        });
        cx.deactivate_window();
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("balance").value(), Some(HIDDEN));
        });
    }

    #[test]
    fn rate_fields_round_trip_even_when_multiplying_by_one_hundred_would_round() {
        for rate in [
            0.,
            0.03,
            0.035,
            -0.99,
            0.12345678901234566,
            1.01,
            f64::MAX,
            f64::MIN_POSITIVE,
        ] {
            assert_eq!(decimal(&percent(rate), true), Some(rate));
        }
        assert_eq!(percent(0.07), "7");
        assert_eq!(percent(0.035), "3.5");
        assert_eq!(percent(-0.001), "-0.1");
    }

    #[test]
    fn rejects_non_numbers_and_malformed_dollar_grouping() {
        for invalid in [
            "", ".", "NaN", "inf", "1,2", "1.00,000", "1,000,", "4.2.0", "12x",
        ] {
            assert_eq!(decimal(invalid, false), None);
        }
        assert_eq!(decimal("1,000,000.75", false), Some(1_000_000.75));
    }
}
