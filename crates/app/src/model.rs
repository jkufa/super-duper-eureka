use std::collections::{BTreeMap, BTreeSet};

use retirement_core::date::CalendarDate;
use retirement_core::scenario::raw::{SalaryFile, ScenarioFile};
use retirement_core::scenario::{
    AccountKind, Compounding, ContributionType, Frequency, GrowthCadence, GrowthKind, Placement,
    SalaryBasis, Scenario,
};
use retirement_sync::{AccountReport, RemoteAccount};
use serde::{Deserialize, Serialize};

use crate::amounts::Amounts;
use jiff::{Timestamp, tz::TimeZone};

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
    /// Fetch days whose deposits you count separately, kept while travel dates the balance
    /// on another day.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub separate_days: BTreeSet<String>,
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
        let mut included = BTreeSet::new();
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
    /// Whether the end date has passed and nothing else is wrong.
    pub fn only_ended(&self, today: CalendarDate) -> bool {
        let extended = Self {
            end_date: Self::empty(today).end_date,
            ..self.clone()
        };
        CalendarDate::parse(&self.end_date).is_some_and(|end| end <= today)
            && extended.scenario(today).is_ok()
    }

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
        let mut seen = BTreeSet::new();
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
            separate_days: BTreeSet::new(),
        };
        if let Some(id) = local {
            let existing = self
                .accounts
                .iter_mut()
                .find(|a| a.id == id && (a.link.is_none() || relinking))
                .ok_or("Choose a manual account that isn't already linked.")?;
            if let Some(old) = &existing.link
                && !old.accepts(remote)
            {
                return Err("The new connection has older data. Refresh and try again.".into());
            }
            existing.record(remote);
            existing.link = Some(Link {
                separate_days: existing
                    .link
                    .take()
                    .map(|old| old.separate_days)
                    .unwrap_or_default(),
                ..link
            });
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
    pub fn refresh(&mut self, report: &AccountReport) -> usize {
        self.identify(&report.identities());
        let mut unavailable = 0;
        for account in self.accounts.iter_mut().filter(|a| a.link.is_some()) {
            if !account.refresh(&report.available) {
                unavailable += 1;
            }
        }
        let mut included = BTreeSet::new();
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

    /// Fingerprints by remote account ID.
    pub fn identities(&self) -> impl Iterator<Item = (String, String)> {
        let links = self.accounts.iter().filter_map(|a| a.link.as_ref());
        links.filter_map(|link| Some((link.remote_id.to_owned(), link.fingerprint.to_owned()?)))
    }

    /// Accounts whose balance is missing or older than the saved one still report who they are,
    /// so a replacement login can match.
    pub fn identify(&mut self, fingerprints: &BTreeMap<String, String>) {
        let links = self.accounts.iter_mut().filter_map(|a| a.link.as_mut());
        for link in links.filter(|link| link.fingerprint.is_none()) {
            link.fingerprint = fingerprints.get(&link.remote_id).cloned();
        }
    }

    /// Dates fetched balances by the day they were fetched in `zone`, but never after `today`.
    pub fn localize(&mut self, zone: &TimeZone, today: CalendarDate) {
        for account in &mut self.accounts {
            let received_at = account.link.as_ref().map(|link| link.received_at.as_str());
            if let Some(day) = received_at.and_then(|at| fetch_day(at, zone, today)) {
                account.date_balance(day);
            }
        }
    }
}

/// The day of an RFC 3339 instant in `zone`, but never after `today`.
pub fn fetch_day(received_at: &str, zone: &TimeZone, today: CalendarDate) -> Option<String> {
    let fetched = received_at.parse::<Timestamp>().ok()?;
    let day = zone.to_datetime(fetched).date().to_string();
    Some(day.min(today.to_string()))
}

impl Link {
    fn fetched_at(&self) -> Option<Timestamp> {
        self.received_at.parse().ok()
    }

    fn accepts(&self, remote: &RemoteAccount) -> bool {
        let next = remote.received_at.parse::<Timestamp>().ok();
        matches!((self.fetched_at(), next), (Some(a), Some(b)) if b >= a)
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
        if !link.accepts(update) {
            return false;
        }
        if link.fingerprint.is_none() {
            link.fingerprint.clone_from(&update.fingerprint);
        }
        self.record(update);
        if let Some(link) = &mut self.link {
            link.received_at.clone_from(&update.received_at);
        }
        true
    }

    /// A repeated fetch keeps its day, because `localize` already dated it.
    fn record(&mut self, remote: &RemoteAccount) {
        let previous = self.link.as_ref().and_then(Link::fetched_at);
        self.balance = remote.balance;
        if previous.is_none() || previous != remote.received_at.parse().ok() {
            self.date_balance(remote.as_of.to_owned());
        }
    }

    /// Each day starts with its deposits included, unless you chose to count them separately.
    fn date_balance(&mut self, day: String) {
        let Some(link) = &mut self.link else {
            self.balance_includes_deposits = true;
            self.balance_as_of = day;
            return;
        };
        if day == self.balance_as_of {
            return;
        }
        if self.balance_includes_deposits {
            link.separate_days.remove(&self.balance_as_of);
        } else {
            link.separate_days
                .insert(std::mem::take(&mut self.balance_as_of));
        }
        self.balance_includes_deposits = !link.separate_days.contains(&day);
        self.balance_as_of = day;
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
    use crate::tests::connection;
    use retirement_core::project::project_scenario;

    fn available(remote: &RemoteAccount) -> AccountReport {
        AccountReport {
            available: vec![remote.clone()],
            ..Default::default()
        }
    }

    fn fetched(received_at: &str, as_of: &str) -> RemoteAccount {
        RemoteAccount {
            raw_type: None,
            fingerprint: Some("stable".into()),
            id: "first".into(),
            connection: connection(1),
            name: "Fidelity".into(),
            institution: "Fidelity".into(),
            balance: 10_000.,
            as_of: as_of.into(),
            received_at: received_at.into(),
        }
    }

    #[test]
    fn an_end_date_is_the_only_fault_a_refresh_may_keep() {
        let today = CalendarDate::new(2026, 12, 14).unwrap();
        let mut plan = Plan::example(today);
        for (end, ended) in [
            ("2026-12-13", true),
            ("2026-12-14", true),
            ("2026-12-15", false),
            ("2026-02-31", false),
        ] {
            plan.end_date = end.into();
            assert_eq!(plan.only_ended(today), ended, "{end}");
        }
        plan.end_date = today.to_string();
        plan.version = 2;
        assert!(!plan.only_ended(today));
    }

    fn opening(plan: &Plan, today: CalendarDate) -> f64 {
        let scenario = plan.scenario(today).unwrap();
        project_scenario(&scenario)
            .unwrap()
            .bands()
            .baseline()
            .total()
            .start_balance()
    }

    #[test]
    fn relinking_on_the_same_day_keeps_deposits_counted_separately() {
        let today = CalendarDate::new(2026, 12, 14).unwrap();
        let mut plan = Plan::empty(today);
        plan.interest.annual_rate = 0.;
        plan.interest.variance = 0.;
        let first = fetched("2026-12-13T15:00:00Z", "2026-12-13");
        plan.attach(&first, None).unwrap();
        let id = plan.accounts[0].id.clone();
        let mut deposit = Rule::monthly(500., None);
        deposit.timing = Timing::OneTime {
            on: "2026-12-13".into(),
        };
        plan.accounts[0].contributions = vec![deposit];
        assert_eq!(opening(&plan, today), 10_000.);
        plan.accounts[0].balance_includes_deposits = false;
        assert_eq!(opening(&plan, today), 10_500.);

        let mut replacement = fetched("2026-12-13T18:00:00Z", "2026-12-13");
        replacement.id = "second".into();
        plan.attach(&replacement, Some(&id)).unwrap();
        assert_eq!(plan.accounts[0].remote_id(), Some("second"));
        assert_eq!(opening(&plan, today), 10_500.);

        let mut later = fetched("2026-12-14T15:00:00Z", "2026-12-14");
        later.id = "third".into();
        plan.attach(&later, Some(&id)).unwrap();
        assert!(plan.accounts[0].balance_includes_deposits);
        assert_eq!(opening(&plan, today), 10_000.);
    }

    #[test]
    fn travelling_west_keeps_fetched_accounts_projecting_and_refreshing() {
        let eastern = TimeZone::get("America/New_York").unwrap();
        let today = CalendarDate::new(2026, 12, 12).unwrap();
        let mut plan = Plan::empty(today);
        let london = fetched("2026-12-13T00:30:00Z", "2026-12-13");
        plan.attach(&london, None).unwrap();
        plan.accounts[0].balance_includes_deposits = false;
        assert!(plan.scenario(today).is_err());

        plan.localize(&eastern, today);
        assert_eq!(plan.accounts[0].balance_as_of, "2026-12-12");
        assert!(plan.accounts[0].balance_includes_deposits);
        assert_eq!(opening(&plan, today), 10_000.);

        assert_eq!(plan.refresh(&available(&london)), 0);
        assert_eq!(plan.accounts[0].balance_as_of, "2026-12-12");

        let mut newer = fetched("2026-12-13T03:00:00Z", "2026-12-12");
        newer.balance = 10_250.;
        assert_eq!(plan.refresh(&available(&newer)), 0);
        assert_eq!(opening(&plan, today), 10_250.);
    }

    #[test]
    fn a_newer_fetch_is_accepted_when_the_local_day_moved_back() {
        let mut plan = Plan::empty(CalendarDate::new(2026, 12, 13).unwrap());
        plan.attach(&fetched("2026-12-13T00:30:00Z", "2026-12-13"), None)
            .unwrap();
        let newer = fetched("2026-12-13T03:00:00Z", "2026-12-12");
        assert_eq!(plan.refresh(&available(&newer)), 0);
        assert_eq!(plan.accounts[0].balance_as_of, "2026-12-12");
    }

    #[test]
    fn localizing_leaves_manual_dates_alone_and_never_passes_today() {
        let mut plan = Plan::example(CalendarDate::new(2026, 12, 13).unwrap());
        plan.attach(&fetched("2026-12-12T17:00:00Z", "2026-12-12"), None)
            .unwrap();
        plan.accounts[3].balance_includes_deposits = false;
        let before = plan.clone();
        let today = CalendarDate::new(2026, 12, 12).unwrap();
        plan.localize(&TimeZone::get("Asia/Tokyo").unwrap(), today);
        assert_eq!(plan, before);
    }

    #[test]
    fn returning_east_restores_the_fetch_day_and_its_deposit_choice() {
        let eastern = TimeZone::get("America/New_York").unwrap();
        let london = TimeZone::get("Europe/London").unwrap();
        let away = CalendarDate::new(2026, 12, 12).unwrap();
        let home = CalendarDate::new(2026, 12, 14).unwrap();
        let snapshot = fetched("2026-12-13T00:30:00Z", "2026-12-13");
        for (included, expected) in [(true, 10_000.), (false, 10_500.)] {
            let mut plan = Plan::empty(home);
            plan.interest.annual_rate = 0.;
            plan.interest.variance = 0.;
            plan.attach(&snapshot, None).unwrap();
            let mut deposit = Rule::monthly(500., None);
            deposit.timing = Timing::OneTime {
                on: "2026-12-13".into(),
            };
            plan.accounts[0].contributions = vec![deposit];
            plan.accounts[0].balance_includes_deposits = included;

            plan.localize(&eastern, away);
            assert_eq!(plan.accounts[0].balance_as_of, "2026-12-12");
            assert!(plan.accounts[0].balance_includes_deposits);
            let mut reopened: Plan =
                serde_json::from_str(&serde_json::to_string(&plan).unwrap()).unwrap();
            reopened.localize(&london, home);
            assert_eq!(reopened.refresh(&available(&snapshot)), 0);
            assert_eq!(reopened.accounts[0].balance_as_of, "2026-12-13");
            assert_eq!(opening(&reopened, home), expected, "{included}");

            reopened.localize(&eastern, away);
            reopened.accounts[0].balance_includes_deposits = false;
            reopened.localize(&london, home);
            assert_eq!(opening(&reopened, home), expected, "{included}");
            reopened.localize(&eastern, away);
            assert!(!reopened.accounts[0].balance_includes_deposits);

            reopened.localize(&london, home);
            reopened.accounts[0].balance_includes_deposits = true;
            reopened.localize(&eastern, away);
            reopened.localize(&london, home);
            assert_eq!(opening(&reopened, home), 10_000.);
        }
    }

    #[test]
    fn an_older_balance_still_identifies_its_account() {
        let mut plan = Plan::empty(CalendarDate::new(2026, 12, 13).unwrap());
        let mut saved = fetched("2026-12-12T17:00:00Z", "2026-12-12");
        saved.fingerprint = None;
        plan.attach(&saved, None).unwrap();
        let mut replacement = fetched("2026-12-12T17:30:00Z", "2026-12-12");
        replacement.id = "replacement".into();
        assert!(plan.linked(&replacement).is_none());

        let mut report = available(&fetched("2026-12-12T16:00:00Z", "2026-12-12"));
        report.available[0].balance = 1.;
        report.available.push(replacement.clone());
        assert_eq!(plan.refresh(&report), 1);
        assert_eq!(plan.accounts[0].balance, 10_000.);
        assert_eq!(plan.linked(&replacement).unwrap().id, plan.accounts[0].id);
        assert!(plan.attach(&replacement, None).is_err());
    }

    #[test]
    fn link_and_refresh_preserve_user_rules_and_reject_stale_or_duplicate_snapshots() {
        let today = CalendarDate::new(2026, 12, 13).unwrap();
        let mut plan = Plan::example(today);
        let manual = plan.accounts[0].clone();
        let mut remote = RemoteAccount {
            raw_type: None,
            fingerprint: Some("stable".into()),
            id: "remote".into(),
            connection: connection(1),
            name: "Fidelity".into(),
            institution: "Fidelity".into(),
            balance: 123.,
            as_of: "2026-12-12".into(),
            received_at: "2026-12-12T12:34:56Z".into(),
        };
        plan.attach(&remote, Some(&manual.id)).unwrap();
        assert!(plan.attach(&remote, None).is_err());
        assert_eq!(plan.accounts.len(), 3);
        assert_eq!(plan.refresh(&AccountReport::default()), 1);
        remote.balance = 789.;
        remote.received_at = "2026-12-12T12:34:55Z".into();
        assert_eq!(plan.refresh(&available(&remote)), 1);
        assert_eq!(plan.accounts[0].balance, 123.);
        remote.received_at = "2026-12-12T12:34:57Z".into();
        assert_eq!(plan.refresh(&available(&remote)), 0);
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
