use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use jiff::{Timestamp, tz::TimeZone};
use ring::digest::{Context, SHA256};
use serde::de::IntoDeserializer;
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use uuid::NonNilUuid;

use crate::{Error, http::Client};

const ACCOUNT_MASK: &str = " ••••";

#[derive(Clone, Debug, PartialEq)]
pub struct RemoteAccount {
    /// Digest of the brokerage and institution account ID, stable across connections when reported.
    pub fingerprint: Option<String>,
    pub id: String,
    /// One of [`AccountReport::logins`].
    pub connection: ConnectionId,
    pub name: String,
    pub raw_type: Option<String>,
    pub institution: String,
    /// Nonnegative USD net value, including securities.
    pub balance: f64,
    /// Local calendar day of the institution fetch, YYYY-MM-DD.
    pub as_of: String,
    /// The same fetch instant in UTC, including subsecond precision when present.
    pub received_at: String,
}

impl RemoteAccount {
    pub fn label(&self) -> &str {
        self.name
            .split_once(ACCOUNT_MASK)
            .map_or(&self.name, |(label, _)| label)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnavailableAccount {
    /// Same digest as [`RemoteAccount::fingerprint`]. A failed balance doesn't hide the identity.
    pub fingerprint: Option<String>,
    pub id: String,
    /// One of [`AccountReport::logins`]. Matches [`Repair::id`] when it needs reconnecting.
    pub connection: ConnectionId,
    pub name: String,
    pub institution: String,
    pub reason: Error,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccountReport {
    /// Every Fidelity login, including those in `repairs`.
    pub logins: BTreeSet<ConnectionId>,
    pub repairs: Vec<Repair>,
    pub available: Vec<RemoteAccount>,
    pub unavailable: Vec<UnavailableAccount>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repair {
    pub name: String,
    pub(super) id: ConnectionId,
}

impl Repair {
    pub fn id(&self) -> ConnectionId {
        self.id
    }
}

impl AccountReport {
    /// Whether any login works, even if its accounts aren't ready.
    pub fn connected(&self) -> bool {
        self.logins.len() > self.repairs.len()
    }

    /// Fingerprints by account ID, whether or not the balance is available.
    pub fn identities(&self) -> BTreeMap<String, String> {
        let available = self.available.iter().map(|a| (&a.id, &a.fingerprint));
        let unavailable = self.unavailable.iter().map(|a| (&a.id, &a.fingerprint));
        available
            .chain(unavailable)
            .filter_map(|(id, fingerprint)| Some((id.to_owned(), fingerprint.to_owned()?)))
            .collect()
    }

    pub(super) fn into_accounts(self) -> Result<Vec<RemoteAccount>, Error> {
        match self.unavailable.first() {
            Some(failure) => Err(failure.reason),
            None => Ok(self.available),
        }
    }
}

crate::object::objects!(
    Connection,
    Brokerage,
    AccountList,
    Identity,
    Institution,
    Details,
    Snapshot,
    Freshness,
    Money
);

/// Identifies one brokerage login. Unlike an account's fingerprint, a new login gets a new ID.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConnectionId(NonNilUuid);

impl fmt::Display for ConnectionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct AccountId(NonNilUuid);

fn text<'de, D: Deserializer<'de>, T: Deserialize<'de>>(reader: D) -> Result<T, D::Error> {
    T::deserialize(String::deserialize(reader)?.into_deserializer())
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Connection {
    name: Option<String>,
    id: ConnectionId,
    brokerage: Brokerage,
    disabled: bool,
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Brokerage {
    #[serde(deserialize_with = "text")]
    slug: Broker,
}

#[derive(Deserialize, PartialEq)]
enum Broker {
    #[serde(rename = "FIDELITY")]
    Fidelity,
    #[serde(other)]
    Other,
}

impl Connection {
    fn needs_reconnect(&self) -> bool {
        self.brokerage.slug == Broker::Fidelity && self.disabled
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
struct AccountList {
    results: Vec<Box<RawValue>>,
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Identity {
    id: AccountId,
    connection_id: ConnectionId,
    #[serde(deserialize_with = "text")]
    kind: Kind,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Investment,
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Institution {
    institution_id: Option<NonNilUuid>,
    institution_account_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Details {
    display_name: Option<String>,
    raw_type: Option<String>,
    masked_account_number: Option<String>,
    is_paper: bool,
    #[serde(default, deserialize_with = "status")]
    status: Option<Status>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Status {
    Open,
    Closed,
    Archived,
    Unavailable,
    #[serde(other)]
    Unknown,
}

fn status<'de, D: Deserializer<'de>>(reader: D) -> Result<Option<Status>, D::Error> {
    Option::<String>::deserialize(reader)?
        .map(|name| Status::deserialize(name.into_deserializer()))
        .transpose()
}

impl Institution {
    fn fingerprint(&self) -> Option<String> {
        let institution = self.institution_id?;
        let account = self.institution_account_id.as_deref()?.trim();
        if account.is_empty() {
            return None;
        }
        let mut digest = Context::new(&SHA256);
        digest.update(institution.to_string().as_bytes());
        digest.update(account.as_bytes());
        Some(URL_SAFE_NO_PAD.encode(digest.finish()))
    }
}

impl Details {
    fn name(&self) -> String {
        let label = [self.display_name.as_deref(), self.raw_type.as_deref()]
            .into_iter()
            .flatten()
            .map(str::trim)
            .find(|s| !s.is_empty() && !s.contains(char::is_control))
            .unwrap_or("Investment account");
        match self
            .masked_account_number
            .as_deref()
            .and_then(|s| s.strip_prefix("****"))
        {
            Some(suffix)
                if suffix.len() == 4
                    && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
                    && !label.ends_with(suffix) =>
            {
                format!("{label}{ACCOUNT_MASK}{suffix}")
            }
            _ => label.to_owned(),
        }
    }
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Snapshot {
    account_id: AccountId,
    net_value: Option<Money>,
    data_freshness: Option<Freshness>,
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Freshness {
    as_of: String,
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Money {
    amount: String,
    #[serde(deserialize_with = "text")]
    currency: Currency,
}

#[derive(Deserialize, PartialEq)]
enum Currency {
    #[serde(rename = "USD")]
    Usd,
    #[serde(other)]
    Other,
}

impl Money {
    fn usd(&self) -> Result<f64, Error> {
        if self.currency != Currency::Usd {
            return Err(Error::Currency);
        }
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        let decimal = match self.amount.split_once('.') {
            Some((whole, fraction)) => digits(whole) && digits(fraction),
            None => digits(&self.amount),
        };
        if !decimal {
            return Err(Error::InvalidBalance);
        }
        let value = self
            .amount
            .parse::<f64>()
            .map_err(|_| Error::InvalidBalance)?;
        let rounded_to_zero =
            value == 0.0 && self.amount.bytes().any(|byte| matches!(byte, b'1'..=b'9'));
        if !value.is_finite() || rounded_to_zero {
            return Err(Error::InvalidBalance);
        }
        Ok(value)
    }
}

struct Balance {
    value: f64,
    fetched: Timestamp,
}

impl Snapshot {
    fn validate(self, requested: AccountId, now: Timestamp) -> Result<Balance, Error> {
        if self.account_id != requested {
            return Err(Error::InvalidResponse);
        }
        let value = self.net_value.ok_or(Error::InvalidBalance)?.usd()?;
        let fetched = self
            .data_freshness
            .ok_or(Error::InvalidTimestamp)?
            .as_of
            .parse::<Timestamp>()
            .map_err(|_| Error::InvalidTimestamp)?;
        if fetched > now || fetched < Timestamp::UNIX_EPOCH {
            return Err(Error::InvalidTimestamp);
        }
        Ok(Balance { value, fetched })
    }
}

struct Investment {
    fingerprint: Option<String>,
    id: AccountId,
    connection: ConnectionId,
    name: String,
    raw_type: Option<String>,
    unavailable: Option<Error>,
}

type Connections = BTreeMap<ConnectionId, Connection>;

impl AccountList {
    fn investments(self, connections: &Connections) -> Result<Vec<Investment>, Error> {
        let mut seen = BTreeSet::new();
        let mut investments = Vec::new();
        for raw in self.results {
            let identity: Identity =
                serde_json::from_str(raw.get()).map_err(|_| Error::InvalidResponse)?;
            if !seen.insert(identity.id) {
                return Err(Error::InvalidResponse);
            }
            if identity.kind != Kind::Investment {
                continue;
            }
            let connection = connections
                .get(&identity.connection_id)
                .ok_or(Error::InvalidResponse)?;
            if connection.brokerage.slug != Broker::Fidelity {
                continue;
            }
            let institution = serde_json::from_str::<Institution>(raw.get()).ok();
            let details = institution
                .as_ref()
                .and_then(|_| serde_json::from_str::<Details>(raw.get()).ok());
            if details.as_ref().is_some_and(|d| d.is_paper) {
                continue;
            }
            let name = details
                .as_ref()
                .map_or_else(|| "Investment account".to_owned(), Details::name);
            let unavailable = match details.as_ref() {
                _ if connection.disabled => Some(Error::Disabled),
                None => Some(Error::InvalidResponse),
                Some(d) => match d.status {
                    None | Some(Status::Open) => None,
                    Some(Status::Closed) => Some(Error::Closed),
                    Some(Status::Archived) => Some(Error::Archived),
                    Some(Status::Unavailable) => Some(Error::Unavailable),
                    Some(Status::Unknown) => Some(Error::UnknownStatus),
                },
            };
            investments.push(Investment {
                fingerprint: institution.as_ref().and_then(Institution::fingerprint),
                raw_type: details.and_then(|d| d.raw_type),
                id: identity.id,
                connection: identity.connection_id,
                name,
                unavailable,
            });
        }
        Ok(investments)
    }
}

impl Client<'_> {
    fn connections(&mut self) -> Result<Connections, Error> {
        let connections: Vec<Connection> = self.read("/authorizations")?;
        let mut by_id = Connections::new();
        for connection in connections {
            if by_id.insert(connection.id, connection).is_some() {
                return Err(Error::InvalidResponse);
            }
        }
        Ok(by_id)
    }

    pub(super) fn report(&mut self) -> Result<AccountReport, Error> {
        let zone = TimeZone::try_system().map_err(|_| Error::TimeZone)?;
        self.report_in(&zone)
    }

    pub(super) fn report_in(&mut self, zone: &TimeZone) -> Result<AccountReport, Error> {
        let connections = self.connections()?;
        let list: AccountList = self.read("/accounts/all")?;
        let mut report = AccountReport::default();
        for connection in connections
            .values()
            .filter(|c| c.brokerage.slug == Broker::Fidelity)
        {
            report.logins.insert(connection.id);
            if connection.needs_reconnect() {
                let name = connection
                    .name
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("Fidelity");
                report.repairs.push(Repair {
                    name: format!("{name} · {:.6}", connection.id.to_string()),
                    id: connection.id,
                });
            }
        }
        let mut stopped = None;
        for account in list.investments(&connections)? {
            let result = match account.unavailable.or(stopped) {
                Some(reason) => Err(reason),
                None => self.balance(account.id),
            };
            let id = account.id.0.to_string();
            let name = account.name;
            let institution = "Fidelity".to_owned();
            match result {
                Ok(balance) => report.available.push(RemoteAccount {
                    fingerprint: account.fingerprint,
                    raw_type: account.raw_type,
                    id,
                    connection: account.connection,
                    name,
                    institution,
                    balance: balance.value,
                    as_of: zone.to_datetime(balance.fetched).date().to_string(),
                    received_at: balance.fetched.to_string(),
                }),
                Err(reason) => {
                    if matches!(reason, Error::RateLimited | Error::Authentication) {
                        stopped = Some(reason);
                    }
                    report.unavailable.push(UnavailableAccount {
                        fingerprint: account.fingerprint,
                        connection: account.connection,
                        id,
                        name,
                        institution,
                        reason,
                    });
                }
            }
        }
        Ok(report)
    }

    fn balance(&mut self, id: AccountId) -> Result<Balance, Error> {
        let path = format!("/accounts/{}/balances/v2", id.0);
        let snapshot: Snapshot = self.read(&path)?;
        snapshot.validate(id, self.now())
    }
}
