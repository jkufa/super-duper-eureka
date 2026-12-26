pub(super) use crate::design::{ACCENT, INK, LINE, MUTED};
use gpui_kit::component::{
    IndexPath,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    searchable_list::SearchableListItem,
    select::{Select, SelectEvent, SelectState},
};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, FontWeight, SharedString, Window, div, px, rgb};
use retirement_core::date::CalendarDate;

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
    pub field: Option<Field>,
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

#[derive(Clone)]
pub(super) struct Field {
    pub id: &'static str,
    state: Entity<InputState>,
    concealed: Option<String>,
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
        cx.subscribe(&state, |editor, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                editor.changed(cx);
            }
        })
        .detach();
        Self {
            id,
            state,
            concealed: None,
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
                concealed: Some(amount.to_string()),
                ..Self::new(id, HIDDEN, "0", window, cx)
            },
            (Some(amount), Amounts::Shown) => Self::new(id, amount.to_string(), "0", window, cx),
            (None, _) => Self::new(id, blank, "0", window, cx),
        }
    }

    pub fn concealed(&self) -> bool {
        self.concealed.is_some()
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.state.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }

    pub fn set(&self, text: String, window: &mut Window, cx: &mut App) {
        self.state
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    pub fn text(&self, cx: &App) -> String {
        self.concealed
            .clone()
            .unwrap_or_else(|| self.state.read(cx).value().trim().to_owned())
    }

    pub fn invalid(&self, message: impl Into<String>) -> Problem {
        Problem {
            field: Some(self.clone()),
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
        Input::new(&self.state)
            .id(self.id)
            .accessibility_id(self.id)
            .aria_label(label)
            .h(px(33.))
            .text_size(px(14.))
            .when(self.concealed(), |input| {
                input
                    .readonly(true)
                    .bg(rgb(crate::design::CANVAS))
                    .text_color(rgb(MUTED))
            })
            .when(invalid == Some(self.id), |input| {
                input
                    .focus_bordered(false)
                    .border_color(rgb(crate::design::LOSS))
            })
    }

    pub fn render(&self, label: &'static str, unit: Unit, invalid: Option<&str>) -> Div {
        let input = self.input(label, invalid);
        let symbol =
            |text: &'static str| div().text_size(px(13.)).text_color(rgb(MUTED)).child(text);
        labelled(
            label,
            match unit {
                Unit::Plain => input,
                Unit::Dollars => input.prefix(symbol("$")),
                Unit::Percent => input.suffix(symbol("%")),
                Unit::Points => input.suffix(symbol("pts")),
            },
        )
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
pub(super) struct Choice<T>(pub T, pub &'static str);

impl<T: Copy + PartialEq> SearchableListItem for Choice<T> {
    type Value = T;

    fn title(&self) -> SharedString {
        self.1.into()
    }

    fn value(&self) -> &T {
        &self.0
    }
}

pub(super) struct Picker<T: Copy + PartialEq + 'static> {
    pub state: Entity<SelectState<Vec<Choice<T>>>>,
    initial: T,
}

impl<T: Copy + PartialEq + 'static> Picker<T> {
    pub fn new(
        initial: T,
        options: Vec<Choice<T>>,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Self {
        let selected = options
            .iter()
            .position(|item| item.0 == initial)
            .map(IndexPath::new);
        let state = cx.new(|cx| SelectState::new(options, selected, window, cx));
        cx.subscribe(&state, |editor, _, _: &SelectEvent<Vec<Choice<T>>>, cx| {
            editor.changed(cx);
        })
        .detach();
        Self { state, initial }
    }

    pub fn value(&self, cx: &App) -> T {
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
    use super::{decimal, percent};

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
