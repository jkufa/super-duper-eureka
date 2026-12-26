# Fidelity sync through SnapTrade Personal

Run this blocking client off the GPUI thread. Create a [Personal API key](https://docs.snaptrade.com/docs/personal-api-key) after enabling two-factor authentication. Enter only the client ID and consumer key in the app. SnapTrade Personal identifies the owner directly, so the client never registers a user or sends a user ID or user secret.

- `Credentials::new` validates the input format locally. A signed request establishes whether SnapTrade accepts the key. `save_credentials` stores both fields in one macOS Keychain item. `load_credentials` returns `None` only for a missing item. `delete_credentials` removes that local item. Manage remote access and key revocation in the [SnapTrade Dashboard](https://dashboard.snaptrade.com/).
- `portal_url` requests a [read-only Fidelity session](https://docs.snaptrade.com/reference/Authentication/Authentication_loginSnapTradeUser). Open the returned link in the system browser immediately. It expires in five minutes. Keep keys and links out of logs, files and command arguments. Pass `None` for a new login or select a disabled connection from `AccountReport::repairs` to [repair that login in place](https://docs.snaptrade.com/docs/fix-broken-connections) and preserve account IDs.
- `account_report` separates usable investments from failures. An active connection can have no accounts yet. Keep the previous balance for unavailable or absent accounts and ignore updates older than the saved fetch timestamp. `accounts` returns an error if any eligible account failed.

[SnapTrade's Fidelity guide](https://support.snaptrade.com/brokerages?p=ad8feaa69a1c83eca04301cfac6e5071&pm=s) lists 401(k) and IRA coverage. NetBenefits requires a retail Fidelity account. Data can lag by 24 hours. Newly opened accounts may require reconnecting and selecting them in Fidelity. [Commercial broker approval rules](https://docs.snaptrade.com/docs/broker-access-guide) apply to commercial keys.

## Requests and dates

Requests use [SnapTrade's root paths and HMAC signature](https://docs.snaptrade.com/docs/request-signatures). Only the browser session uses POST. The client checks [connections](https://docs.snaptrade.com/reference/Connections/Connections_listBrokerageAuthorizations) and reads [all accounts](https://docs.snaptrade.com/reference/Account%20Information/AccountInformation_listAllUserAccounts). The [OpenAPI contract](https://docs.snaptrade.com/openapi.yaml) defines one `results` array with no pagination parameters. An unexpected page envelope fails discovery instead of reporting partial results as complete.

For real Fidelity investment accounts, the [v2 balance](https://docs.snaptrade.com/reference/Account%20Information/AccountInformation_getAccountBalancesV2) must match the account ID and contain a nonnegative USD `net_value.amount`. The client ignores cash, buying power and cached account-list totals. The report carries the optional account-list `raw_type` separately from the display name so a nickname can still receive a category suggestion. This requires no extra request. `received_at` is the institution fetch time from `data_freshness.as_of` in UTC. `as_of` is that instant's local calendar date. Older snapshots keep their actual date. Missing or future timestamps fail that account. No trading or paid refresh endpoint is called.

## Dependencies and tests

Rust's standard library provides none of the protocol or platform facilities below.

- `curl` uses macOS system libcurl for blocking HTTPS with bounded transfers and redirects disabled. `url` encodes the signed query and parses the portal link.
- `ring` signs with HMAC-SHA256 and `base64` encodes the digest. `zeroize` clears credential fields and temporary buffers on drop.
- `security-framework` wraps Keychain operations safely. `security-framework-sys` supplies the item-not-found constant.
- `uuid` validates provider IDs before they enter request paths. Existing workspace dependencies handle JSON (`serde`, `serde_json`), timestamps and local dates (`jiff`), and displayable errors (`thiserror`).

Run `cargo test -p retirement-sync` and `cargo clippy -p retirement-sync --all-targets -- -D warnings`. Tests use a loopback server, synthetic keys and a fixed clock. They exercise Keychain record encoding and error handling without reading or modifying the user's Keychain.
