use std::fmt;

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

use crate::Error;

/// The only persistent secret is one local Keychain item containing the pair.
pub struct Credentials(KeyPair);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
struct KeyPair {
    client_id: String,
    consumer_key: String,
}

crate::object::objects!(KeyPair);

impl Drop for KeyPair {
    fn drop(&mut self) {
        self.client_id.zeroize();
        self.consumer_key.zeroize();
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Credentials([redacted])")
    }
}

impl Credentials {
    pub fn new(client_id: String, consumer_key: String) -> Result<Self, Error> {
        Self::try_from(KeyPair {
            client_id,
            consumer_key,
        })
    }

    pub(super) fn client_id(&self) -> &str {
        &self.0.client_id
    }

    pub(super) fn consumer_key(&self) -> &[u8] {
        self.0.consumer_key.as_bytes()
    }

    fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Error> {
        let mut bytes = Zeroizing::new(Vec::new());
        KeyPair::serialize(&self.0, &mut serde_json::Serializer::new(&mut *bytes))
            .map_err(|_| Error::Keychain)?;
        Ok(bytes)
    }

    fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let pair: KeyPair =
            serde_json::from_slice(bytes).map_err(|_| Error::InvalidStoredCredentials)?;
        Self::try_from(pair).map_err(|_| Error::InvalidStoredCredentials)
    }
}

impl TryFrom<KeyPair> for Credentials {
    type Error = Error;

    fn try_from(pair: KeyPair) -> Result<Self, Error> {
        if [&pair.client_id, &pair.consumer_key]
            .iter()
            .any(|text| text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_graphic()))
        {
            return Err(Error::InvalidCredentials);
        }
        Ok(Self(pair))
    }
}

/// Only a missing item means no credentials have been saved.
pub fn load_credentials() -> Result<Option<Credentials>, Error> {
    keychain::read()?
        .map(|bytes| Credentials::decode(&bytes))
        .transpose()
}

pub fn save_credentials(credentials: &Credentials) -> Result<(), Error> {
    keychain::write(&credentials.encode()?)
}

/// Removes the local key only. Already absent is a successful deletion.
pub fn delete_credentials() -> Result<(), Error> {
    keychain::delete()
}

#[cfg(target_os = "macos")]
mod keychain {
    use security_framework::passwords::{
        PasswordOptions, delete_generic_password, generic_password, set_generic_password,
    };
    use security_framework_sys::base::errSecItemNotFound;
    use zeroize::Zeroizing;

    use crate::Error;

    const SERVICE: &str = "com.retirement-calculator.snaptrade.personal";
    const OWNER: &str = "owner";

    fn optional<T>(result: security_framework::base::Result<T>) -> Result<Option<T>, Error> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.code() == errSecItemNotFound => Ok(None),
            Err(_) => Err(Error::Keychain),
        }
    }

    pub(super) fn read() -> Result<Option<Zeroizing<Vec<u8>>>, Error> {
        let options = PasswordOptions::new_generic_password(SERVICE, OWNER);
        optional(generic_password(options).map(Zeroizing::new))
    }

    pub(super) fn write(bytes: &[u8]) -> Result<(), Error> {
        set_generic_password(SERVICE, OWNER, bytes).map_err(|_| Error::Keychain)
    }

    pub(super) fn delete() -> Result<(), Error> {
        optional(delete_generic_password(SERVICE, OWNER)).map(|_| ())
    }

    #[cfg(test)]
    mod tests {
        use security_framework::base::Error as Status;
        use security_framework_sys::base::{errSecAuthFailed, errSecItemNotFound};

        use super::{Error, optional};

        #[test]
        fn only_item_not_found_is_an_empty_vault() {
            let missing = Err::<(), _>(Status::from_code(errSecItemNotFound));
            let denied = Err::<(), _>(Status::from_code(errSecAuthFailed));
            assert_eq!(optional(missing), Ok(None));
            assert_eq!(optional(denied), Err(Error::Keychain));
            assert_eq!(optional(Ok(())), Ok(Some(())));
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod keychain {
    use zeroize::Zeroizing;

    use crate::Error;

    pub(super) fn read() -> Result<Option<Zeroizing<Vec<u8>>>, Error> {
        Err(Error::Keychain)
    }

    pub(super) fn write(_: &[u8]) -> Result<(), Error> {
        Err(Error::Keychain)
    }

    pub(super) fn delete() -> Result<(), Error> {
        Err(Error::Keychain)
    }
}

#[cfg(test)]
mod tests {
    use super::{Credentials, Error};

    #[test]
    fn credentials_are_redacted_and_the_vault_round_trips_both_values() {
        let credentials =
            Credentials::new("example-client".into(), "example-key+/=".into()).unwrap();
        let encoded = credentials.encode().unwrap();
        let loaded = Credentials::decode(&encoded).unwrap();
        assert_eq!(loaded.client_id(), "example-client");
        assert_eq!(loaded.consumer_key(), b"example-key+/=");
        assert_eq!(format!("{loaded:?}"), "Credentials([redacted])");
    }

    #[test]
    fn invalid_keys_are_rejected_at_input_and_on_load() {
        for invalid in ["", " ", "client id", "key\r\n", "\0", "κ"] {
            assert_eq!(
                Credentials::new(invalid.into(), "test-only".into()).unwrap_err(),
                Error::InvalidCredentials
            );
            assert_eq!(
                Credentials::new("id".into(), invalid.into()).unwrap_err(),
                Error::InvalidCredentials
            );
        }
        for bytes in [
            r#"{"client_id":"id","consumer_key":""}"#,
            r#"{"client_id":"id","consumer_key":"test-only","extra":true}"#,
            r#"{"consumer_key":"test-only"}"#,
            r#"["id","test-only"]"#,
            "test-only",
        ] {
            let error = Credentials::decode(bytes.as_bytes()).unwrap_err();
            assert_eq!(error, Error::InvalidStoredCredentials);
            assert!(!format!("{error:?} {error}").contains("test-only"));
        }
    }
}
