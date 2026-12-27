use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use jiff::{
    Timestamp,
    tz::{TimeZone, offset},
};
use serde_json::{Value, json};

use super::{AccountReport, Client, ConnectionId, Credentials, Error, RemoteAccount};

const ID: &str = "917c8734-8470-4a3e-a18f-57c3f2ee6631";
const SECOND: &str = "43294ea6-87d8-477b-9eec-d70a0b7364ec";
const THIRD: &str = "49004a65-1d0f-4a97-9cbe-c51e76fc9d76";
const CONNECTION: &str = "87b24961-b51e-4db8-9226-f198f6518a89";
const OTHER: &str = "c1766aca-c8dc-416d-a114-05a3cbcbb344";
const QUERY: &str = "clientId=example%2Bclient%26org&timestamp=1715123456";
const PORTAL: &str = "https://app.snaptrade.com/snapTrade/redeemToken?token=sample%3D&broker=FIDELITY&connectionPortalVersion=v4";
const ZONE: TimeZone = TimeZone::fixed(offset(-4));

fn connection(id: &str, broker: &str, disabled: bool) -> Value {
    json!({
        "id":id, "name":"Connection-1", "disabled":disabled, "type":"read",
        "brokerage":{"slug":broker, "display_name":"Brokerage"}
    })
}

fn login(id: &str) -> ConnectionId {
    serde_json::from_value(json!(id)).unwrap()
}

fn active() -> Value {
    json!([connection(CONNECTION, "FIDELITY", false)])
}

fn investment(id: &str) -> Value {
    json!({
        "kind":"investment", "id":id, "connection_id":CONNECTION,
        "display_name":"Roth IRA", "raw_type":"Retirement", "masked_account_number":"****8443",
        "status":"open", "is_paper":false,
        "sync_status":{"balances":"2024-05-07 00:32:54.000000+00:00"},
        "net_value":{"amount":111.22,"currency":"USD"}
    })
}

fn balance(id: &str) -> Value {
    json!({
        "account_id":id, "cash_or_margin":"unknown",
        "net_value":{"amount":"520692.19","currency":"USD"},
        "cash":[{"currency":"USD","amount":"121610.45"}],
        "buying_power":[{"currency":"USD","amount":"1208463.36","basis":"margin"}],
        "margin":{"loan_balances":[]},
        "data_freshness":{"as_of":"2024-05-05T22:30:00.123456-04:00"}
    })
}

struct Reply {
    status: u16,
    body: String,
}

fn ok(value: Value) -> Reply {
    Reply {
        status: 200,
        body: value.to_string(),
    }
}

fn failure(status: u16) -> Reply {
    Reply {
        status,
        body: "private error text".to_owned(),
    }
}

struct Request {
    line: String,
    headers: String,
    body: String,
}

impl Request {
    fn assert_signed(&self, method: &str, path: &str, signature: &str) {
        assert_eq!(self.line, format!("{method} {path}?{QUERY} HTTP/1.1"));
        assert!(
            self.headers
                .lines()
                .any(|s| s == format!("Signature: {signature}"))
        );
        assert!(!self.headers.contains("test-only") && !self.body.contains("test-only"));
        if method == "GET" {
            assert_eq!(self.body, "");
        }
    }

    fn read(socket: &TcpStream) -> Option<Self> {
        let mut reader = BufReader::new(socket);
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap() == 0 {
            return None;
        }
        let mut headers = String::new();
        while !headers.ends_with("\r\n\r\n") {
            assert_ne!(reader.read_line(&mut headers).unwrap(), 0);
        }
        let length = headers
            .lines()
            .find_map(|s| s.strip_prefix("Content-Length: "))
            .map(|s| s.parse().unwrap())
            .unwrap_or(0);
        let mut bytes = vec![0; length];
        reader.read_exact(&mut bytes).unwrap();
        Some(Self {
            line: line.trim_end().to_owned(),
            headers,
            body: String::from_utf8(bytes).unwrap(),
        })
    }
}

fn exchange<T>(replies: Vec<Reply>, run: impl FnOnce(&mut Client<'_>) -> T) -> (T, Vec<Request>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let mut replies = replies.into_iter();
        let mut requests = Vec::new();
        for incoming in listener.incoming() {
            let mut socket = incoming.unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let Some(request) = Request::read(&socket) else {
                break;
            };
            requests.push(request);
            let Reply { status, body } = replies.next().expect("unexpected request");
            let location = if status == 302 {
                "Location: /unexpected\r\n"
            } else {
                ""
            };
            write!(socket, "HTTP/1.1 {status} Status\r\n{location}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        assert_eq!(replies.len(), 0, "missing request");
        requests
    });
    let credentials = Credentials::new("example+client&org".into(), "test-only".into()).unwrap();
    let origin = format!("http://{address}");
    let mut client = Client::local(&credentials, &origin, || {
        Timestamp::from_second(1_715_123_456).unwrap()
    });
    let result = run(&mut client);
    drop(TcpStream::connect(address).unwrap());
    (result, server.join().unwrap())
}

fn report(replies: Vec<Reply>) -> Result<AccountReport, Error> {
    exchange(replies, |client| client.report_in(&ZONE)).0
}

#[test]
fn signs_the_personal_requests_and_keeps_the_actual_local_fetch_date() {
    let (result, requests) = exchange(
        vec![
            ok(active()),
            ok(json!({"results":[investment(ID)]})),
            ok(balance(ID)),
        ],
        |client| client.report_in(&ZONE),
    );
    requests[0].assert_signed(
        "GET",
        "/authorizations",
        "MpwnUNiVVpVkSo52qKgB/k3N7qiZxUEOD/+sqfysHBQ=",
    );
    requests[1].assert_signed(
        "GET",
        "/accounts/all",
        "nkPBewlxKmVehvX7jwgAP/Q7RFYn5a9/eBPlmgM60Rw=",
    );
    requests[2].assert_signed(
        "GET",
        &format!("/accounts/{ID}/balances/v2"),
        "GM3rFoERrOUPCO/LQCxP0wc/ezVaEWJt6a2vU0qFqSM=",
    );
    let accounts = result.unwrap().into_accounts().unwrap();
    assert_eq!(
        accounts,
        [RemoteAccount {
            raw_type: Some("Retirement".into()),
            fingerprint: None,
            id: ID.to_owned(),
            connection: login(CONNECTION),
            name: "Roth IRA ••••8443".to_owned(),
            institution: "Fidelity".to_owned(),
            balance: 520692.19,
            as_of: "2024-05-05".to_owned(),
            received_at: "2024-05-06T02:30:00.123456Z".to_owned()
        }]
    );
}

#[test]
fn account_type_is_optional_and_independent_of_the_display_name() {
    let mut unnamed_type = investment(ID);
    unnamed_type.as_object_mut().unwrap().remove("raw_type");
    let mut nickname = investment(SECOND);
    nickname["display_name"] = json!("Long term");
    nickname["raw_type"] = json!("401(k)");
    let result = report(vec![
        ok(active()),
        ok(json!({"results":[unnamed_type, nickname]})),
        ok(balance(ID)),
        ok(balance(SECOND)),
    ])
    .unwrap();
    assert_eq!(result.available[0].raw_type, None);
    assert_eq!(result.available[1].raw_type.as_deref(), Some("401(k)"));
    assert_eq!(result.available[1].name, "Long term ••••8443");
}

#[test]
fn requests_a_fidelity_read_only_portal_without_commercial_credentials() {
    let (result, requests) = exchange(
        vec![ok(json!({"redirectURI":PORTAL,"sessionId":"test"}))],
        |client| super::portal::url(client, None),
    );
    assert_eq!(result.unwrap(), PORTAL);
    requests[0].assert_signed(
        "POST",
        "/snapTrade/login",
        "vmu07QQqtnni/UrZ71l1DTnq+uspf0j01YlxYMtHaPA=",
    );
    assert!(
        requests[0]
            .headers
            .contains("Content-Type: application/json")
    );
    assert_eq!(
        requests[0].body,
        r#"{"broker":"FIDELITY","connectionType":"read"}"#
    );
}

#[test]
fn choose_a_disabled_connection_or_open_an_independent_one() {
    let (result, requests) = exchange(
        vec![
            ok(json!([
                connection(OTHER, "FIDELITY", true),
                connection(CONNECTION, "FIDELITY", true),
                connection(THIRD, "OTHER", true)
            ])),
            ok(json!({"results":[]})),
            ok(json!({"redirectURI":PORTAL})),
            ok(json!({"redirectURI":PORTAL})),
        ],
        |client| {
            let report = client.report_in(&ZONE)?;
            assert_eq!(report.repairs.len(), 2);
            let repair = report
                .repairs
                .iter()
                .find(|r| r.id() == login(OTHER))
                .unwrap();
            super::portal::url(client, Some(repair))?;
            super::portal::url(client, None)
        },
    );
    assert_eq!(result.unwrap(), PORTAL);
    assert_eq!(
        requests[2].body,
        json!({"broker":"FIDELITY","connectionType":"read","reconnect":OTHER}).to_string()
    );
    assert!(!requests[3].body.contains("reconnect"));
}

#[test]
fn disabled_connections_never_supply_cached_balances() {
    let outcome = report(vec![
        ok(json!([connection(CONNECTION, "FIDELITY", true)])),
        ok(json!({"results":[investment(ID)]})),
    ])
    .unwrap();
    assert!(outcome.available.is_empty());
    assert_eq!(outcome.unavailable[0].id, ID);
    assert_eq!(outcome.unavailable[0].reason, Error::Disabled);
    assert_eq!(outcome.into_accounts(), Err(Error::Disabled));
}

#[test]
fn a_disabled_link_without_account_rows_can_still_be_repaired_after_key_setup() {
    let disabled = || ok(json!([connection(CONNECTION, "FIDELITY", true)]));
    let (result, requests) = exchange(
        vec![
            disabled(),
            ok(json!({"results":[]})),
            ok(json!({"redirectURI":PORTAL})),
        ],
        |client| {
            let report = client.report_in(&ZONE)?;
            assert!(!report.connected());
            assert_eq!(report.logins, BTreeSet::from([login(CONNECTION)]));
            super::portal::url(client, report.repairs.first())
        },
    );
    assert_eq!(result.unwrap(), PORTAL);
    assert!(requests[2].body.contains(CONNECTION));
}

#[test]
fn an_unconnected_personal_key_is_not_a_brokerage_error() {
    let result = report(vec![ok(json!([])), ok(json!({"results":[]}))]).unwrap();
    assert!(result.into_accounts().unwrap().is_empty());
}

#[test]
fn skips_unrelated_brokers_paper_and_noninvestment_accounts() {
    let mut paper = investment(ID);
    paper["is_paper"] = json!(true);
    let mut unrelated = investment(SECOND);
    unrelated["connection_id"] = json!(OTHER);
    let mut deposit = investment(THIRD);
    deposit["kind"] = json!("deposit");
    let result = report(vec![
        ok(json!([
            connection(CONNECTION, "FIDELITY", false),
            connection(OTHER, "OTHER", false)
        ])),
        ok(json!({"results":[unrelated,deposit,paper]})),
    ])
    .unwrap();
    assert_eq!(
        result,
        AccountReport {
            logins: BTreeSet::from([login(CONNECTION)]),
            ..Default::default()
        }
    );
}

#[test]
fn one_failed_balance_does_not_discard_other_accounts_or_create_false_zeros() {
    let mut incomplete = balance(ID);
    incomplete["net_value"] = Value::Null;
    let mut unnamed = investment(THIRD);
    unnamed["display_name"] = Value::Null;
    unnamed["masked_account_number"] = json!("1234567890");
    unnamed.as_object_mut().unwrap().remove("status");
    let mut zero = balance(THIRD);
    zero["net_value"]["amount"] = json!("0.00");
    zero["data_freshness"]["as_of"] = json!("2024-05-07T23:10:56Z");
    let result = report(vec![
        ok(active()),
        ok(json!({"results":[investment(ID),investment(SECOND),unnamed]})),
        ok(incomplete),
        failure(503),
        ok(zero),
    ])
    .unwrap();
    assert_eq!(result.available.len(), 1);
    assert_eq!(result.available[0].id, THIRD);
    assert_eq!(result.available[0].name, "Retirement");
    assert_eq!(result.available[0].balance, 0.0);
    assert_eq!(result.available[0].as_of, "2024-05-07");
    assert_eq!(result.unavailable.len(), 2);
    assert_eq!(result.unavailable[0].reason, Error::InvalidBalance);
    assert_eq!(result.unavailable[1].reason, Error::Service);
    assert_eq!(result.into_accounts(), Err(Error::InvalidBalance));
}

#[test]
fn zero_balance_is_valid_with_open_or_null_account_status() {
    for status in [json!("open"), Value::Null] {
        let mut account = investment(ID);
        account["status"] = status;
        let mut zero = balance(ID);
        zero["net_value"]["amount"] = json!("0.00");
        let result = report(vec![
            ok(active()),
            ok(json!({"results":[account]})),
            ok(zero),
        ])
        .unwrap();
        assert!(result.unavailable.is_empty());
        assert_eq!(result.available[0].balance, 0.0);
    }
}

#[test]
fn reports_the_provider_status_without_inferring_closure() {
    for (status, message) in [
        (
            "closed",
            "SnapTrade reports this Fidelity account as closed.",
        ),
        (
            "archived",
            "SnapTrade reports this Fidelity account as archived.",
        ),
        (
            "unavailable",
            "SnapTrade cannot access this Fidelity account. Check your Fidelity connection.",
        ),
        (
            "unexpected",
            "SnapTrade returned an unrecognized account status. Try refreshing accounts.",
        ),
    ] {
        let mut account = investment(ID);
        account["status"] = json!(status);
        let result = report(vec![ok(active()), ok(json!({"results":[account]}))]).unwrap();
        assert!(result.available.is_empty());
        assert_eq!(result.unavailable[0].reason.to_string(), message);
    }
}

#[test]
fn never_refreshes_inactive_and_malformed_accounts() {
    let mut closed = investment(ID);
    closed["status"] = json!("closed");
    let mut invalid = investment(SECOND);
    invalid["is_paper"] = Value::Null;
    let result = report(vec![
        ok(active()),
        ok(json!({"results":[closed,invalid,investment(THIRD)]})),
        ok(balance(THIRD)),
    ])
    .unwrap();
    assert_eq!(result.available[0].id, THIRD);
    assert_eq!(result.unavailable[0].reason, Error::Closed);
    assert_eq!(result.unavailable[1].reason, Error::InvalidResponse);
}

#[test]
fn checks_balance_identity_currency_net_value_and_freshness() {
    for (pointer, replacement, reason) in [
        ("/account_id", json!(SECOND), Error::InvalidResponse),
        ("/net_value/currency", json!("CAD"), Error::Currency),
        (
            "/net_value/currency",
            json!({"USD":null}),
            Error::InvalidResponse,
        ),
        ("/net_value/amount", json!("-1.20"), Error::InvalidBalance),
        ("/net_value/amount", json!("NaN"), Error::InvalidBalance),
        ("/net_value/amount", json!(123), Error::InvalidResponse),
        ("/net_value/amount", json!("1.3e5"), Error::InvalidBalance),
        (
            "/net_value/amount",
            json!("9".repeat(400)),
            Error::InvalidBalance,
        ),
        (
            "/net_value/amount",
            json!(format!("0.{}1", "0".repeat(400))),
            Error::InvalidBalance,
        ),
        (
            "/net_value",
            json!(["25.00", "USD"]),
            Error::InvalidResponse,
        ),
        ("/data_freshness", Value::Null, Error::InvalidTimestamp),
        (
            "/data_freshness/as_of",
            json!("2024-05-08T00:00:00-01:00"),
            Error::InvalidTimestamp,
        ),
        (
            "/data_freshness/as_of",
            json!("2024-05-07T23:10:56.000001Z"),
            Error::InvalidTimestamp,
        ),
        (
            "/data_freshness/as_of",
            json!("2024-05-05"),
            Error::InvalidTimestamp,
        ),
        (
            "/data_freshness/as_of",
            json!("2024-05-05T13:00:00"),
            Error::InvalidTimestamp,
        ),
    ] {
        let mut data = balance(ID);
        *data.pointer_mut(pointer).unwrap() = replacement;
        let result = report(vec![
            ok(active()),
            ok(json!({"results":[investment(ID)]})),
            ok(data),
        ])
        .unwrap();
        assert_eq!(result.into_accounts(), Err(reason), "{pointer}");
    }
}

#[test]
fn rejects_invalid_discovery_and_partial_account_lists() {
    for accounts in [
        json!({}),
        json!({"results":null}),
        json!([[]]),
        json!({"results":[investment(ID),investment(ID)]}),
        json!({"results":[],"pagination":{"offset":0,"limit":100,"total":101}}),
        json!({"results":[investment("../other")]}),
        json!({"results":[investment("00000000-0000-0000-0000-000000000000")]}),
    ] {
        assert_eq!(
            report(vec![ok(active()), ok(accounts)]),
            Err(Error::InvalidResponse)
        );
    }
    let two = json!([
        connection(CONNECTION, "FIDELITY", false),
        connection(CONNECTION, "FIDELITY", true)
    ]);
    assert_eq!(report(vec![ok(two)]), Err(Error::InvalidResponse));
    let mut unknown = investment(ID);
    unknown["connection_id"] = json!(OTHER);
    assert_eq!(
        report(vec![ok(active()), ok(json!({"results":[unknown]}))]),
        Err(Error::InvalidResponse)
    );
    let mut incomplete = active();
    incomplete[0].as_object_mut().unwrap().remove("disabled");
    assert_eq!(report(vec![ok(incomplete)]), Err(Error::InvalidResponse));
}

#[test]
fn refuses_oversized_responses_even_when_the_json_is_valid() {
    let body = format!("[]{}", " ".repeat(4 * 1024 * 1024));
    assert_eq!(
        report(vec![Reply { status: 200, body }]),
        Err(Error::InvalidResponse)
    );
}

#[test]
fn stops_sending_requests_after_auth_failure_or_rate_limiting() {
    for (status, reason) in [(401, Error::Authentication), (429, Error::RateLimited)] {
        let result = report(vec![
            ok(active()),
            ok(json!({"results":[investment(ID),investment(SECOND)]})),
            failure(status),
        ])
        .unwrap();
        assert_eq!(result.unavailable.len(), 2);
        assert!(result.unavailable.iter().all(|a| a.reason == reason));
    }
}

#[test]
fn never_follows_api_redirects_or_exposes_response_text() {
    for (status, reason) in [
        (200, Error::InvalidResponse),
        (302, Error::Service),
        (401, Error::Authentication),
        (403, Error::Forbidden),
        (408, Error::Timeout),
        (429, Error::RateLimited),
        (503, Error::Service),
    ] {
        let error = report(vec![failure(status)]).unwrap_err();
        assert_eq!(error, reason);
        for secret in ["private error text", "example", "test-only", "Signature:"] {
            assert!(!format!("{error:?} {error}").contains(secret));
        }
    }
}

#[test]
fn brokerage_identity_survives_connection_changes_without_saving_raw_account_numbers() {
    let mut first = investment(ID);
    first["institution_id"] = json!(OTHER);
    first["institution_account_id"] = json!("000123456789");
    let mut second = first.clone();
    second["id"] = json!(SECOND);
    second["connection_id"] = json!(THIRD);
    let result = report(vec![
        ok(json!([
            connection(CONNECTION, "FIDELITY", false),
            connection(THIRD, "FIDELITY", false)
        ])),
        ok(json!({"results":[first,second]})),
        ok(balance(ID)),
        ok(balance(SECOND)),
    ])
    .unwrap();
    assert_eq!(result.available.len(), 2);
    assert!(result.available[0].fingerprint.is_some());
    assert_eq!(
        result.available[0].fingerprint,
        result.available[1].fingerprint
    );
    assert!(!format!("{result:?}").contains("000123456789"));
}

#[test]
fn a_malformed_label_does_not_hide_the_identity_of_an_expired_login() {
    let mut expired = investment(ID);
    expired["institution_id"] = json!(OTHER);
    expired["institution_account_id"] = json!("000123456789");
    let mut replacement = expired.clone();
    replacement["id"] = json!(SECOND);
    replacement["connection_id"] = json!(THIRD);
    expired["raw_type"] = json!(401);
    let result = report(vec![
        ok(json!([
            connection(CONNECTION, "FIDELITY", true),
            connection(THIRD, "FIDELITY", false)
        ])),
        ok(json!({"results":[expired,replacement]})),
        ok(balance(SECOND)),
    ])
    .unwrap();
    assert!(result.unavailable[0].fingerprint.is_some());
    assert_eq!(
        result.unavailable[0].fingerprint,
        result.available[0].fingerprint
    );
    assert_eq!(result.unavailable[0].connection, result.repairs[0].id());
}

#[test]
fn an_expired_login_still_identifies_its_account_for_the_replacement() {
    let mut expired = investment(ID);
    expired["institution_id"] = json!(OTHER);
    expired["institution_account_id"] = json!("000123456789");
    let mut replacement = expired.clone();
    replacement["id"] = json!(SECOND);
    replacement["connection_id"] = json!(THIRD);
    let result = report(vec![
        ok(json!([
            connection(CONNECTION, "FIDELITY", true),
            connection(THIRD, "FIDELITY", false)
        ])),
        ok(json!({"results":[expired,replacement]})),
        ok(balance(SECOND)),
    ])
    .unwrap();
    assert_eq!(result.unavailable[0].reason, Error::Disabled);
    assert!(result.unavailable[0].fingerprint.is_some());
    assert_eq!(
        result.unavailable[0].fingerprint,
        result.available[0].fingerprint
    );
    assert!(!format!("{result:?}").contains("000123456789"));
}
