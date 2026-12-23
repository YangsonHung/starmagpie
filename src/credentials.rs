use crate::github::Error;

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
