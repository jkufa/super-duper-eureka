use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use curl::easy::{Easy, List};
use jiff::Timestamp;
use ring::hmac;
use serde::Serialize;
use serde::de::DeserializeOwned;
use url::form_urlencoded;
use zeroize::Zeroizing;

use crate::{Credentials, Error};

const API: &str = "https://api.snaptrade.com";
const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const SYNC_TIMEOUT: Duration = Duration::from_secs(90);

type Body<'a> = BTreeMap<&'a str, &'a str>;

#[derive(Serialize)]
struct SignaturePayload<'a> {
    content: Option<&'a Body<'a>>,
    path: &'a str,
    query: &'a str,
}

impl SignaturePayload<'_> {
    fn sign(&self, key: &[u8]) -> Result<String, Error> {
        let bytes = serde_json::to_vec(self).map_err(|_| Error::InvalidCredentials)?;
        let key = hmac::Key::new(hmac::HMAC_SHA256, key);
        Ok(STANDARD.encode(hmac::sign(&key, &bytes)))
    }
}

pub(super) struct Client<'a> {
    credentials: &'a Credentials,
    http: Easy,
    origin: &'a str,
    now: fn() -> Timestamp,
    deadline: Instant,
}

impl<'a> Client<'a> {
    pub(super) fn new(credentials: &'a Credentials) -> Self {
        Self {
            credentials,
            http: Easy::new(),
            origin: API,
            now: Timestamp::now,
            deadline: Instant::now() + SYNC_TIMEOUT,
        }
    }

    #[cfg(test)]
    pub(super) fn local(
        credentials: &'a Credentials,
        origin: &'a str,
        now: fn() -> Timestamp,
    ) -> Self {
        assert!(origin.starts_with("http://127.0.0.1:"));
        Self {
            origin,
            now,
            ..Self::new(credentials)
        }
    }

    pub(super) fn now(&self) -> Timestamp {
        (self.now)()
    }

    pub(super) fn read<T: DeserializeOwned>(&mut self, path: &str) -> Result<T, Error> {
        self.request(path, None)
    }

    pub(super) fn login(&mut self, content: &Body<'_>) -> Result<crate::portal::Login, Error> {
        self.request("/snapTrade/login", Some(content))
    }

    fn request<T: DeserializeOwned>(
        &mut self,
        path: &str,
        content: Option<&Body<'_>>,
    ) -> Result<T, Error> {
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("clientId", self.credentials.client_id())
            .append_pair("timestamp", &self.now().as_second().to_string())
            .finish();
        let payload = SignaturePayload {
            content,
            path,
            query: &query,
        };
        let signature = payload.sign(self.credentials.consumer_key())?;
        let mut headers = List::new();
        headers.append("Accept: application/json")?;
        headers.append(&format!("Signature: {signature}"))?;
        let http = &mut self.http;
        http.reset();
        http.url(&format!("{}{path}?{query}", self.origin))?;
        http.useragent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ))?;
        http.proxy("")?;
        http.follow_location(false)?;
        http.connect_timeout(Duration::from_secs(8))?;
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining < Duration::from_millis(1) {
            return Err(Error::Timeout);
        }
        http.timeout(remaining.min(REQUEST_TIMEOUT))?;
        if let Some(body) = content {
            headers.append("Content-Type: application/json")?;
            let bytes = serde_json::to_vec(body).map_err(|_| Error::InvalidCredentials)?;
            http.post_fields_copy(&bytes)?;
        }
        http.http_headers(headers)?;
        let mut bytes = Zeroizing::new(Vec::new());
        {
            let mut transfer = http.transfer();
            transfer.write_function(|chunk| {
                if chunk.len() > MAX_RESPONSE_BYTES - bytes.len() {
                    return Ok(0);
                }
                bytes.extend_from_slice(chunk);
                Ok(chunk.len())
            })?;
            transfer.perform()?;
        }
        match http.response_code()? {
            200 => serde_json::from_slice(&bytes).map_err(|_| Error::InvalidResponse),
            401 => Err(Error::Authentication),
            403 => Err(Error::Forbidden),
            408 | 504 => Err(Error::Timeout),
            429 => Err(Error::RateLimited),
            _ => Err(Error::Service),
        }
    }
}

impl From<curl::Error> for Error {
    fn from(error: curl::Error) -> Self {
        if error.is_operation_timedout() {
            Self::Timeout
        } else if error.is_write_error() {
            Self::InvalidResponse
        } else {
            Self::Network
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{API, Body, Client, Credentials, Error, Instant, SignaturePayload};

    #[test]
    fn signs_the_published_snaptrade_example() {
        let content = Body::from([("substring", "AAPL")]);
        let payload = SignaturePayload {
            content: Some(&content),
            path: "/symbols",
            query: "clientId=YOUR_CLIENT_ID&timestamp=1715123456",
        };
        assert_eq!(
            serde_json::to_string(&payload).unwrap(),
            r#"{"content":{"substring":"AAPL"},"path":"/symbols","query":"clientId=YOUR_CLIENT_ID&timestamp=1715123456"}"#
        );
        assert_eq!(
            payload.sign(b"YOUR_CONSUMER_KEY").unwrap(),
            "TIrAXRIywVDtud68tti2kh1fDmzi/2aNdmhABjvabMw="
        );
    }

    #[test]
    fn a_timeout_cannot_become_an_unlimited_request() {
        assert_eq!(API, "https://api.snaptrade.com");
        let credentials = Credentials::new("sample".into(), "test-only".into()).unwrap();
        let mut client = Client::local(&credentials, "http://127.0.0.1:0", jiff::Timestamp::now);
        client.deadline = Instant::now();
        assert_eq!(client.read::<()>("/accounts/all"), Err(Error::Timeout));
    }
}
