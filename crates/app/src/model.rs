use retirement_core::date::CalendarDate;
use retirement_core::scenario::raw::{SalaryFile, ScenarioFile};
use retirement_core::scenario::{
    AccountKind, Compounding, ContributionType, Frequency, GrowthCadence, GrowthKind, Placement,
    SalaryBasis, Scenario,
};
use retirement_sync::RemoteAccount;
use serde::{Deserialize, Serialize};

use crate::amounts::Amounts;

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plan {
    pub version: u8,
    pub end_date: String,
    pub interest: Interest,
    pub salary: Salary,
    pub accounts: Vec<Account>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Interest {
    pub annual_rate: f64,
    pub variance: f64,
    pub compounding: Compounding,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Salary {
    pub annual_base: f64,
    pub annual_raise_rate: f64,
    pub as_of: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub kind: AccountKind,
    pub included: bool,
    pub balance: f64,
    pub balance_as_of: String,
    #[serde(default)]
    pub balance_includes_deposits: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annual_rate: Option<f64>,
    pub contributions: Vec<Rule>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<Link>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Link {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    pub remote_id: String,
    pub received_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    #[serde(rename = "type")]
    pub contribution_type: ContributionType,
    pub amount: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salary_basis: Option<SalaryBasis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub growth: Option<Growth>,
    pub timing: Timing,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Growth {
    #[serde(rename = "type")]
    pub kind: GrowthKind,
    pub amount: f64,
    pub cadence: GrowthCadence,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "frequency", rename_all = "camelCase", deny_unknown_fields)]
pub enum Timing {
    OneTime {
        on: String,
    },
    Weekly {},
    Biweekly {},
    Semimonthly {},
    Monthly {
        #[serde(skip_serializing_if = "Option::is_none")]
        day: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        placement: Option<Placement>,
    },
    Annual {
        month: u8,
        #[serde(skip_serializing_if = "Option::is_none")]
        day: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        placement: Option<Placement>,
    },
}

impl Salary {
    pub fn validated(&self) -> Option<retirement_core::scenario::Salary> {
        let file = SalaryFile::deserialize(serde_json::to_value(self).ok()?).ok()?;
        retirement_core::scenario::Salary::parse(&file).ok()
    }
}

impl Plan {
    pub fn empty(today: CalendarDate) -> Self {
        Self {
            version: 1,
            end_date: format!("{:04}-01-01", today.year() + 30),
            interest: Interest {
                annual_rate: 0.06,
                variance: 0.02,
                compounding: Compounding::Monthly,
            },
            salary: Salary {
                annual_base: 0.,
                annual_raise_rate: 0.,
                as_of: today.to_string(),
            },
            accounts: vec![],
        }
    }

    pub fn scenario(&self, today: CalendarDate) -> Result<Scenario, String> {
        let mut included = std::collections::BTreeSet::new();
        for key in self
            .accounts
            .iter()
            .filter(|a| a.included)
            .filter_map(Account::fingerprint)
        {
            if !included.insert(key) {
                return Err(
                    "This Fidelity account is already included. Exclude its other copy first."
                        .into(),
                );
            }
        }
        let mut raw = serde_json::to_value(self).map_err(|e| e.to_string())?;
        for account in raw["accounts"].as_array_mut().into_iter().flatten() {
            if let Some(object) = account.as_object_mut() {
                object.remove("link");
            }
        }
        let file = ScenarioFile::deserialize(raw).map_err(|e| e.to_string())?;
        Scenario::parse(file, today).map_err(|e| e.to_string())
    }
}

impl Plan {
    pub fn example(today: CalendarDate) -> Self {
        let mut plan = Self::empty(today);
        plan.salary.annual_base = 110_000.;
        plan.salary.annual_raise_rate = 0.03;
        plan.accounts = [
            ("Workplace 401(k)", AccountKind::Pretax, 84_500., 800.),
            ("Roth IRA", AccountKind::Roth, 22_100., 400.),
            ("Brokerage", AccountKind::Taxable, 12_300., 250.),
        ]
        .into_iter()
        .map(|(name, kind, balance, amount)| Account {
            id: new_id(),
            name: name.into(),
            kind,
            included: true,
            balance,
            balance_as_of: today.to_string(),
            balance_includes_deposits: false,
            annual_rate: None,
            link: None,
            contributions: vec![Rule::monthly(amount, None)],
        })
        .collect();
        plan
    }

    pub fn has_duplicate_links(&self) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        self.accounts
            .iter()
            .filter_map(Account::fingerprint)
            .any(|f| !seen.insert(f))
    }

    pub fn linked(&self, remote: &RemoteAccount) -> Option<&Account> {
        self.accounts
            .iter()
            .find(|a| a.remote_id() == Some(&remote.id))
            .or_else(|| {
                let key = remote.fingerprint.as_deref()?;
                self.accounts.iter().find(|a| a.fingerprint() == Some(key))
            })
    }

    pub fn attach(&mut self, remote: &RemoteAccount, local: Option<&str>) -> Result<(), String> {
        let previous = self.linked(remote);
        if let Some(account) = previous
            && (local != Some(&account.id) || account.remote_id() == Some(&remote.id))
        {
            return Err("That Fidelity account is already in your plan.".into());
        }
        let relinking = previous.is_some();
        let link = Link {
            fingerprint: remote.fingerprint.to_owned(),
            remote_id: remote.id.to_owned(),
            received_at: remote.received_at.to_owned(),
        };
        if let Some(id) = local {
            let existing = self
                .accounts
                .iter_mut()
                .find(|a| a.id == id && (a.link.is_none() || relinking))
                .ok_or("Choose a manual account that isn't already linked.")?;
            if let Some(old) = &existing.link
                && !old.accepts(remote, &existing.balance_as_of)
            {
                return Err("The new connection has older data. Refresh and try again.".into());
            }
            existing.balance_includes_deposits = true;
            existing.link = Some(link);
            existing.balance = remote.balance;
            existing.balance_as_of.clone_from(&remote.as_of);
        } else {
            self.accounts.push(Account {
                id: new_id(),
                name: remote.name.to_owned(),
                kind: suggested_kind(remote),
                included: true,
                balance: remote.balance,
                balance_as_of: remote.as_of.to_owned(),
                balance_includes_deposits: true,
                annual_rate: None,
                contributions: Vec::new(),
                link: Some(link),
            });
        }
        Ok(())
    }

    /// Returns the number of linked accounts without a usable fresh snapshot.
    pub fn refresh(&mut self, accounts: &[RemoteAccount]) -> usize {
        let mut unavailable = 0;
        for account in self.accounts.iter_mut().filter(|a| a.link.is_some()) {
            if !account.refresh(accounts) {
                unavailable += 1;
            }
        }
        let mut included = std::collections::BTreeSet::new();
        for account in self.accounts.iter_mut().filter(|a| a.included) {
            if let Some(key) = account
                .link
                .as_ref()
                .and_then(|link| link.fingerprint.as_deref())
                && !included.insert(key)
            {
                account.included = false;
            }
        }
        unavailable
    }
}

impl Link {
    fn accepts(&self, remote: &RemoteAccount, date: &str) -> bool {
        let previous = self.received_at.parse::<jiff::Timestamp>();
        let next = remote.received_at.parse::<jiff::Timestamp>();
        matches!((previous, next), (Ok(a), Ok(b)) if b>=a)
            && remote.as_of.as_str() >= date
            && !matches!((&self.fingerprint,&remote.fingerprint),(Some(a),Some(b)) if a!=b)
    }
}

impl Account {
    pub fn refresh(&mut self, accounts: &[RemoteAccount]) -> bool {
        let Some(link) = &mut self.link else {
            return false;
        };
        let Some(update) = accounts.iter().find(|a| a.id == link.remote_id) else {
            return false;
        };
        if !link.accepts(update, &self.balance_as_of) {
            return false;
        }
        if link.fingerprint.is_none() {
            link.fingerprint.clone_from(&update.fingerprint);
        }
        link.received_at.clone_from(&update.received_at);
        if update.as_of != self.balance_as_of {
            self.balance_includes_deposits = true;
        }
        self.balance = update.balance;
        self.balance_as_of.clone_from(&update.as_of);
        true
    }

    fn fingerprint(&self) -> Option<&str> {
        self.link.as_ref()?.fingerprint.as_deref()
    }

    pub fn remote_id(&self) -> Option<&str> {
        self.link.as_ref().map(|link| link.remote_id.as_str())
    }

    pub fn category(&self) -> &'static str {
        category(self.kind)
    }
}

pub fn category(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Pretax => "Pre-tax",
        AccountKind::Roth => "Roth",
        AccountKind::Taxable => "Taxable",
        AccountKind::Other => "Other",
    }
}

pub fn suggested_kind(remote: &RemoteAccount) -> AccountKind {
    let name = remote.label();
    let description = format!("{} {name}", remote.raw_type.as_deref().unwrap_or_default());
    let words: Vec<_> = description
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let has = |term: &str| words.iter().any(|word| word == term);
    let phrase = |a: &str, b: &str| words.windows(2).any(|pair| pair == [a, b]);
    if has("roth") {
        AccountKind::Roth
    } else if has("hsa") || has("529") || phrase("health", "savings") {
        AccountKind::Other
    } else if has("401k")
        || phrase("401", "k")
        || has("403b")
        || phrase("403", "b")
        || has("457b")
        || phrase("457", "b")
        || phrase("pre", "tax")
        || has("pretax")
        || (has("ira")
            && ["traditional", "rollover", "sep", "simple"]
                .iter()
                .any(|term| has(term)))
    {
        AccountKind::Pretax
    } else if !has("ira")
        && !has("retirement")
        && (phrase("cash", "management")
            || ["taxable", "brokerage", "individual", "joint", "wros", "tod"]
                .iter()
                .any(|term| has(term)))
    {
        AccountKind::Taxable
    } else {
        AccountKind::Other
    }
}

impl Timing {
    pub fn frequency(&self) -> Frequency {
        match self {
            Self::OneTime { .. } => Frequency::Once,
            Self::Weekly {} => Frequency::Weekly,
            Self::Biweekly {} => Frequency::Biweekly,
            Self::Semimonthly {} => Frequency::Semimonthly,
            Self::Monthly { .. } => Frequency::Monthly,
            Self::Annual { .. } => Frequency::Annual,
        }
    }
}

pub fn basis_label(basis: SalaryBasis) -> &'static str {
    match basis {
        SalaryBasis::Annual => "annual salary",
        SalaryBasis::Monthly => "monthly pay",
        SalaryBasis::Biweekly => "biweekly pay",
        SalaryBasis::Weekly => "weekly pay",
        SalaryBasis::Daily => "daily pay",
        SalaryBasis::PerContribution => "salary",
    }
}

impl Rule {
    pub fn monthly(amount: f64, start: Option<CalendarDate>) -> Self {
        Self {
            id: new_id(),
            name: "Monthly deposit".into(),
            enabled: true,
            contribution_type: ContributionType::Flat,
            amount,
            salary_basis: None,
            growth: None,
            timing: Timing::Monthly {
                day: None,
                placement: Some(Placement::End),
            },
            start_date: start.map(|day| day.to_string()),
            end_date: None,
        }
    }

    pub fn description(&self, amounts: Amounts) -> String {
        let amount = match self.contribution_type {
            ContributionType::Flat => amounts.cents(self.amount),
            ContributionType::SalaryPercent => {
                let basis = basis_label(
                    self.salary_basis
                        .unwrap_or(self.timing.frequency().default_basis()),
                );
                format!("{}% of {basis}", self.amount)
            }
        };
        let frequency = match &self.timing {
            Timing::OneTime { on } => on.to_owned(),
            Timing::Weekly {} => "Weekly".into(),
            Timing::Biweekly {} => "Biweekly".into(),
            Timing::Semimonthly {} => "Twice monthly".into(),
            Timing::Monthly { .. } => "Monthly".into(),
            Timing::Annual { .. } => "Annually".into(),
        };
        format!("{frequency} · {amount}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use retirement_core::project::project_scenario;

    #[test]
    fn link_and_refresh_preserve_user_rules_and_reject_stale_or_duplicate_snapshots() {
        let today = CalendarDate::new(2026, 12, 13).unwrap();
        let mut plan = Plan::example(today);
        let manual = plan.accounts[0].clone();
        let mut remote = RemoteAccount {
            raw_type: None,
            fingerprint: Some("stable".into()),
            id: "remote".into(),
            name: "Fidelity".into(),
            institution: "Fidelity".into(),
            balance: 123.,
            as_of: "2026-12-12".into(),
            received_at: "2026-12-12T12:34:56Z".into(),
        };
        plan.attach(&remote, Some(&manual.id)).unwrap();
        assert!(plan.attach(&remote, None).is_err());
        assert_eq!(plan.accounts.len(), 3);
        assert_eq!(plan.refresh(&[]), 1);
        remote.balance = 789.;
        remote.received_at = "2026-12-12T12:34:55Z".into();
        assert_eq!(plan.refresh(std::slice::from_ref(&remote)), 1);
        assert_eq!(plan.accounts[0].balance, 123.);
        remote.received_at = "2026-12-12T12:34:57Z".into();
        assert_eq!(plan.refresh(&[remote]), 0);
        assert_eq!(plan.accounts[0].balance, 789.);
        assert_eq!(plan.accounts[0].contributions, manual.contributions);
        assert_eq!(plan.accounts[0].name, manual.name);
        let restored: Plan = serde_json::from_str(&serde_json::to_string(&plan).unwrap()).unwrap();
        let scenario = restored.scenario(today).unwrap();
        assert_eq!(
            project_scenario(&scenario).unwrap().stale_accounts().len(),
            1
        );
    }
}
