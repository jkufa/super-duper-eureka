use gpui_kit::{App, Global};
use serde::{Deserialize, Serialize};

pub const HIDDEN: &str = "••••••";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Amounts {
    Shown,
    Hidden,
}

impl Global for Amounts {}

impl Amounts {
    pub fn of(cx: &App) -> Self {
        *cx.global()
    }

    pub fn dollars(self, amount: f64) -> String {
        self.reveal(|| grouped(amount, 0))
    }

    pub fn cents(self, amount: f64) -> String {
        self.reveal(|| grouped(amount, 2))
    }

    pub fn projected(self, amount: f64) -> String {
        self.reveal(|| {
            if amount.abs() >= 1e12 {
                format!("${amount:.3e}")
            } else {
                grouped(amount, 0)
            }
        })
    }

    pub fn tick(self, amount: f64) -> String {
        self.reveal(|| abbreviated(amount))
    }

    pub fn shows_loss(self, amount: f64) -> bool {
        self == Self::Shown && amount < 0.
    }

    fn reveal(self, text: impl FnOnce() -> String) -> String {
        match self {
            Self::Shown => text(),
            Self::Hidden => format!("${HIDDEN}"),
        }
    }
}

fn grouped(amount: f64, precision: usize) -> String {
    if !amount.is_finite() {
        return "—".into();
    }
    let digits = format!("{:.precision$}", amount.abs());
    let whole = digits.find('.').unwrap_or(digits.len());
    let negative = amount < 0. && digits.bytes().any(|byte| byte > b'0');
    let mut text = String::from(if negative { "-$" } else { "$" });
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && i < whole && (whole - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(ch);
    }
    text
}

fn abbreviated(value: f64) -> String {
    if value >= 1e15 {
        return format!("${value:.2e}");
    }
    let (unit, suffix) = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")]
        .into_iter()
        .find(|(unit, _)| value >= *unit)
        .unwrap_or((1., ""));
    let number = format!("{:.3}", value / unit);
    format!(
        "${}{suffix}",
        number.trim_end_matches('0').trim_end_matches('.')
    )
}

#[cfg(test)]
mod tests {
    use super::Amounts::{Hidden, Shown};

    #[test]
    fn whole_dollars_and_trace_cents_group_after_rounding() {
        assert_eq!(Shown.dollars(999.99), "$1,000");
        assert_eq!(Shown.dollars(-0.01), "$0");
        assert_eq!(Shown.dollars(-1234567.8), "-$1,234,568");
        assert_eq!(Shown.dollars(1e20), "$100,000,000,000,000,000,000");
        assert_eq!(Shown.cents(-0.03), "-$0.03");
        assert_eq!(Shown.cents(999.999), "$1,000.00");
        assert_eq!(Shown.projected(999_999_999_999.), "$999,999,999,999");
        assert_eq!(Shown.projected(1e12), "$1.000e12");
    }

    #[test]
    fn dollar_ticks_preserve_fractional_units() {
        assert_eq!(Shown.tick(0.), "$0");
        assert_eq!(Shown.tick(12.5), "$12.5");
        assert_eq!(Shown.tick(500_000.), "$500K");
        assert_eq!(Shown.tick(1_250_000.), "$1.25M");
    }

    #[test]
    fn shown_losses_start_below_zero() {
        assert!(Shown.shows_loss(-0.01));
        assert!(!Shown.shows_loss(0.));
        assert!(!Shown.shows_loss(0.01));
    }

    #[test]
    fn hidden_amounts_disclose_neither_sign_nor_magnitude() {
        for amount in [0., -0.03, 7., 1234567.8, 1e20, f64::INFINITY] {
            for text in [
                Hidden.dollars(amount),
                Hidden.cents(amount),
                Hidden.projected(amount),
                Hidden.tick(amount),
            ] {
                assert_eq!(text, "$••••••");
            }
            assert!(!Hidden.shows_loss(amount));
        }
    }
}
