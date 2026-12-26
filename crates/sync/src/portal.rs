use std::collections::BTreeMap;

use serde::Deserialize;
use url::Url;

use crate::{Error, http::Client};

crate::object::objects!(Login);

#[derive(Deserialize)]
#[serde(remote = "Self")]
pub(super) struct Login {
    #[serde(rename = "redirectURI")]
    url: String,
}

impl Login {
    fn validated(self) -> Result<String, Error> {
        let url = Url::parse(&self.url).map_err(|_| Error::InvalidPortal)?;
        if !self
            .url
            .starts_with("https://app.snaptrade.com/snapTrade/redeemToken?")
            || url.as_str() != self.url
            || url.fragment().is_some()
        {
            return Err(Error::InvalidPortal);
        }
        let mut token_found = false;
        for (key, value) in url.query_pairs() {
            if key == "token" {
                if token_found || value.trim().is_empty() {
                    return Err(Error::InvalidPortal);
                }
                token_found = true;
            }
            if (key == "broker" && value != "FIDELITY")
                || (key == "connectionType" && value != "read")
                || key == "customRedirect"
            {
                return Err(Error::InvalidPortal);
            }
        }
        token_found.then_some(self.url).ok_or(Error::InvalidPortal)
    }
}

pub(super) fn url(
    client: &mut Client<'_>,
    repair: Option<&crate::Repair>,
) -> Result<String, Error> {
    let reconnect = repair.map(|link| link.id().to_string());
    let content = [("broker", "FIDELITY"), ("connectionType", "read")]
        .into_iter()
        .chain(reconnect.as_deref().map(|id| ("reconnect", id)))
        .collect::<BTreeMap<_, _>>();
    client.login(&content)?.validated()
}

#[cfg(test)]
mod tests {
    use super::{Error, Login};

    #[test]
    fn rejects_portal_spoofing_or_conflicting_permissions() {
        for url in [
            "http://app.snaptrade.com/snapTrade/redeemToken?token=t",
            "https://app.snaptrade.com.evil.test/snapTrade/redeemToken?token=t",
            "https://app.snaptrade.com@evil.test/snapTrade/redeemToken?token=t",
            "https://app.snaptrade.com:8000/snapTrade/redeemToken?token=t",
            "https://app.snaptrade.com/redirect?token=t",
            "https://app.snaptrade.com/snapTrade/redeemToken?token=t\n",
            "https://app.snaptrade.com/snapTrade/redeemToken?token=t#example",
            "https://app.snaptrade.com/snapTrade/redeemToken?token=",
            "https://app.snaptrade.com/snapTrade/redeemToken?sessionId=1",
            "https://app.snaptrade.com/snapTrade/redeemToken?token=a&token=b",
            "https://app.snaptrade.com/snapTrade/redeemToken?token=t&connectionType=trade",
            "https://app.snaptrade.com/snapTrade/redeemToken?token=t&broker=ANOTHER",
            "https://app.snaptrade.com/snapTrade/redeemToken?token=t&customRedirect=https://evil.test/",
            "file:///some/path",
        ] {
            assert_eq!(
                Login {
                    url: url.to_owned()
                }
                .validated(),
                Err(Error::InvalidPortal),
                "{url}"
            );
        }
    }
}
