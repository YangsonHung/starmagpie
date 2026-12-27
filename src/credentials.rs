use crate::github::{Error, User};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// A version prefix keeps an old single-token value distinguishable. A newline also
// prevents older clients from using the entire keychain record as a bearer token.
const PREFIX: &str = "StarMagpie-v1\n";

#[derive(Serialize, Deserialize)]
struct Entry {
    login: String,
    token: String,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Vault(BTreeMap<u64, Entry>);

impl Vault {
    pub fn decode(value: &str) -> Result<Option<Self>, Error> {
        if let Some(json) = value.strip_prefix(PREFIX) {
            return serde_json::from_str(json)
                .map(Some)
                .map_err(|_| Error::InvalidCredential);
        }
        if value.starts_with("StarMagpie-v") {
            return Err(Error::InvalidCredential);
        }
        Ok(None)
    }

    pub fn load(credentials: &dyn Credentials) -> Result<Self, Error> {
        match credentials.load()? {
            Some(raw) => Self::decode(&raw)?.ok_or(Error::InvalidCredential),
            None => Ok(Self::default()),
        }
    }

    pub fn users(&self) -> Vec<User> {
        self.0
            .iter()
            .map(|(&id, entry)| User {
                id,
                login: entry.login.clone(),
            })
            .collect()
    }

    pub fn token(mut self, id: u64) -> Result<String, Error> {
        self.0
            .remove(&id)
            .map(|entry| entry.token)
            .ok_or(Error::MissingToken)
    }

    pub fn insert(&mut self, user: &User, token: &str) {
        self.0.insert(
            user.id,
            Entry {
                login: user.login.clone(),
                token: token.to_owned(),
            },
        );
    }

    pub fn remove(&mut self, id: u64) {
        self.0.remove(&id);
    }

    pub fn save(&self, credentials: &dyn Credentials) -> Result<(), Error> {
        if self.0.is_empty() {
            return credentials.remove();
        }
        let value = serde_json::to_string(self).map_err(|_| Error::InvalidCredential)?;
        credentials.save(&format!("{PREFIX}{value}"))
    }
}

pub trait Credentials: Send + Sync {
    fn load(&self) -> Result<Option<String>, Error>;
    fn load_swift(&self) -> Result<Option<String>, Error> {
        Ok(None)
    }
    fn save(&self, token: &str) -> Result<(), Error>;
    fn remove(&self) -> Result<(), Error>;
}

pub struct Keychain;

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use security_framework::passwords::{self, PasswordOptions};
    use security_framework_sys::base::errSecItemNotFound;

    fn rust_options() -> PasswordOptions {
        let mut key = PasswordOptions::new_generic_password(
            "com.yangsonhung.StarMagpie.rust",
            "github-token",
        );
        key.set_access_synchronized(Some(false));
        key
    }

    fn read(options: PasswordOptions) -> Result<Option<String>, Error> {
        match passwords::generic_password(options) {
            Ok(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| Error::InvalidCredential),
            Err(error) if error.code() == errSecItemNotFound => Ok(None),
            Err(error) => Err(Error::Keychain(error.code())),
        }
    }

    impl Credentials for Keychain {
        fn load(&self) -> Result<Option<String>, Error> {
            read(rust_options())
        }

        fn load_swift(&self) -> Result<Option<String>, Error> {
            // This entry is read-only. Writes and deletes use rust_options only.
            read(PasswordOptions::new_generic_password(
                "com.yangsonhung.StarMagpie",
                "github-token",
            ))
        }

        fn save(&self, token: &str) -> Result<(), Error> {
            passwords::set_generic_password_options(token.as_bytes(), rust_options())
                .map_err(|error| Error::Keychain(error.code()))
        }

        fn remove(&self) -> Result<(), Error> {
            match passwords::delete_generic_password_options(rust_options()) {
                Ok(()) => Ok(()),
                Err(error) if error.code() == errSecItemNotFound => Ok(()),
                Err(error) => Err(Error::Keychain(error.code())),
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
impl Credentials for Keychain {
    fn load(&self) -> Result<Option<String>, Error> {
        Ok(None)
    }

    fn save(&self, _token: &str) -> Result<(), Error> {
        Err(Error::Unsupported)
    }

    fn remove(&self) -> Result<(), Error> {
        Err(Error::Unsupported)
    }
}
