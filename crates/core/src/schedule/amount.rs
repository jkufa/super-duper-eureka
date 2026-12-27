use crate::date::CalendarDate;
use crate::scenario::{
    ContributionRule, ContributionType, Frequency, GrowthCadence, GrowthKind, Salary, SalaryBasis,
    Scenario,
};

const MONTHS_PER_YEAR: i32 = 12;

/// Dollars a year. In a year before `salary.as_of`, the raises are undone by dividing by a
/// positive whole power.
pub(crate) fn salary_in_year(scenario: &Scenario, year: i16) -> f64 {
    let salary = scenario.salary();
    let raise = 1.0 + salary.annual_raise_rate();
    let years_after_as_of = i32::from(year) - i32::from(salary.as_of().year());
    if years_after_as_of >= 0 {
        salary.annual_base() * raise.powi(years_after_as_of)
    } else {
        salary.annual_base() / raise.powi(-years_after_as_of)
    }
}

pub(super) fn deposit_amount(
    scenario: &Scenario,
    rule: &ContributionRule,
    date: CalendarDate,
) -> f64 {
    let grown = grown_amount(rule, date);
    match rule.contribution_type() {
        ContributionType::Flat => grown,
        ContributionType::SalaryPercent => {
            let salary = salary_in_year(scenario, date.year());
            salary_share(
                salary,
                grown,
                rule.salary_basis(),
                rule.timing().frequency(),
            )
        }
    }
}

impl Frequency {
    /// Standard annual pay periods. An actual calendar year can contain an extra payday.
    pub fn periods(self) -> u16 {
        match self {
            Self::Once | Self::Annual => 1,
            Self::Weekly => 52,
            Self::Biweekly => 26,
            Self::Semimonthly => 24,
            Self::Monthly => 12,
        }
    }
}

impl SalaryBasis {
    fn divisor(self, frequency: Frequency) -> u16 {
        match self {
            Self::Annual => 1,
            Self::Monthly => 12,
            Self::Biweekly => 26,
            Self::Weekly => 52,
            Self::Daily => 365,
            Self::PerContribution => frequency.periods(),
        }
    }

    pub fn matches_frequency(self, frequency: Frequency) -> bool {
        self.divisor(frequency) == frequency.periods()
    }
}

fn salary_share(salary: f64, percent: f64, basis: SalaryBasis, frequency: Frequency) -> f64 {
    (salary / f64::from(basis.divisor(frequency))) * (percent / 100.0)
}

impl Salary {
    /// Dollars per deposit and for a standard year at base pay, before raises or growth.
    pub fn contribution_preview(
        self,
        percent: f64,
        basis: SalaryBasis,
        frequency: Frequency,
    ) -> Option<(f64, f64)> {
        if !percent.is_finite()
            || percent < 0.0
            || (frequency == Frequency::Once && basis == SalaryBasis::PerContribution)
        {
            return None;
        }
        let deposit = salary_share(self.annual_base(), percent, basis, frequency);
        let annual = deposit * f64::from(frequency.periods());
        annual.is_finite().then_some((deposit, annual))
    }
}

fn grown_amount(rule: &ContributionRule, date: CalendarDate) -> f64 {
    let Some(growth) = rule.growth() else {
        return rule.amount();
    };
    let months = whole_months_between(growth.start(), date);
    let periods = match growth.cadence() {
        GrowthCadence::Annual => months.div_euclid(MONTHS_PER_YEAR),
        GrowthCadence::Monthly => months,
    };
    match growth.kind() {
        GrowthKind::Percent => rule.amount() * (1.0 + growth.amount() / 100.0).powi(periods),
        GrowthKind::Flat => rule.amount() + growth.amount() * f64::from(periods),
    }
}

/// The largest `n` for which `start` plus `n` months, the day clamped, is on or before `end`.
fn whole_months_between(start: CalendarDate, end: CalendarDate) -> i32 {
    let months = (i32::from(end.year()) - i32::from(start.year())) * MONTHS_PER_YEAR
        + i32::from(end.month())
        - i32::from(start.month());
    let start_plus_months = end.with_day_clamped(start.day());
    if start_plus_months > end {
        months - 1
    } else {
        months
    }
}
