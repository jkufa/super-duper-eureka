//! Blocking, read-only access to the owner's Fidelity accounts through SnapTrade Personal.
//! Run Keychain operations and HTTP requests on a background thread.

mod account;
mod credentials;
mod http;
mod object;
mod portal;

pub use account::{AccountReport, ConnectionId, RemoteAccount, Repair, UnavailableAccount};
pub use credentials::{Credentials, delete_credentials, load_credentials, save_credentials};

use http::Client;

/// A short-lived browser URL for read-only Fidelity access. Treat it as a secret.
pub fn portal_url(credentials: &Credentials, repair: Option<&Repair>) -> Result<String, Error> {
    portal::url(&mut Client::new(credentials), repair)
}

/// Returns every eligible account or the first failure. Use [`account_report`] for partial results.
pub fn accounts(credentials: &Credentials) -> Result<Vec<RemoteAccount>, Error> {
    account_report(credentials)?.into_accounts()
}

/// Balances and failures are separate so a failed lookup cannot replace an existing balance.
pub fn account_report(credentials: &Credentials) -> Result<AccountReport, Error> {
    Client::new(credentials).report()
}

/// Contains no credentials, URLs, HTTP bodies or brokerage identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Enter the client ID and consumer key from SnapTrade Personal.")]
    InvalidCredentials,
    #[error("Could not access the macOS Keychain. Check Keychain access and try again.")]
    Keychain,
    #[error("The saved SnapTrade key could not be read. Enter it again.")]
    InvalidStoredCredentials,
    #[error("Could not reach SnapTrade. Check your internet connection and try again.")]
    Network,
    #[error("SnapTrade timed out. Try again later.")]
    Timeout,
    #[error("SnapTrade rejected the signature. Check your Personal key and Mac clock.")]
    Authentication,
    #[error("SnapTrade denied access. Check the permissions on your Personal key.")]
    Forbidden,
    #[error("SnapTrade's request limit was reached. Wait before trying again.")]
    RateLimited,
    #[error("SnapTrade could not complete the request. Try again later.")]
    Service,
    #[error("SnapTrade returned incomplete or inconsistent data. Try again later.")]
    InvalidResponse,
    #[error("The SnapTrade connection link could not be verified. Request a new link.")]
    InvalidPortal,
    #[error("Fidelity access expired. Reconnect Fidelity to resume updates.")]
    Disabled,
    #[error("SnapTrade reports this Fidelity account as closed.")]
    Closed,
    #[error("SnapTrade reports this Fidelity account as archived.")]
    Archived,
    #[error("SnapTrade cannot access this Fidelity account. Check your Fidelity connection.")]
    Unavailable,
    #[error("SnapTrade returned an unrecognized account status. Try refreshing accounts.")]
    UnknownStatus,
    #[error("Fidelity has not reported a usable net value for this account.")]
    InvalidBalance,
    #[error("Only balances reported in USD can be imported.")]
    Currency,
    #[error("The balance has no valid fetch time. Check your Mac clock and try again.")]
    InvalidTimestamp,
    #[error("Could not determine the local time zone. Check your Mac's date and time settings.")]
    TimeZone,
}

#[cfg(test)]
mod tests;
