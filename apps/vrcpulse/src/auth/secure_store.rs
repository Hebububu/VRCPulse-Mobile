//! Platform implementations of `vrc_engine::SecureStore`.
//!
//! - Windows / macOS: the OS credential store (Credential Manager / Keychain) via
//!   `keyring`, so desktop dev builds stay signed in across restarts.
//! - Android / iOS / other: in-memory for now, so the session lasts until the app
//!   closes. The Keystore and Keychain (`AfterFirstUnlockThisDeviceOnly`) shims are
//!   task T16 in the design doc.

use std::sync::Arc;

use vrc_engine::SecureStore;

pub fn platform_store() -> Arc<dyn SecureStore> {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        Arc::new(keyring_store::KeyringStore)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Arc::new(vrc_engine::MemoryStore::default())
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
mod keyring_store {
    use keyring::{Entry, Error};
    use vrc_engine::{SecureStore, StoreError};

    const SERVICE: &str = "VRCPulse";

    pub struct KeyringStore;

    fn entry(key: &str) -> Result<Entry, StoreError> {
        Entry::new(SERVICE, key).map_err(map_err)
    }

    fn map_err(e: Error) -> StoreError {
        match e {
            Error::NoStorageAccess(inner) => StoreError::Unavailable(inner.to_string()),
            other => StoreError::Failed(other.to_string()),
        }
    }

    impl SecureStore for KeyringStore {
        fn load(&self, key: &str) -> Result<Option<String>, StoreError> {
            match entry(key)?.get_password() {
                Ok(v) => Ok(Some(v)),
                Err(Error::NoEntry) => Ok(None),
                Err(e) => Err(map_err(e)),
            }
        }

        fn save(&self, key: &str, value: &str) -> Result<(), StoreError> {
            entry(key)?.set_password(value).map_err(map_err)
        }

        fn delete(&self, key: &str) -> Result<(), StoreError> {
            match entry(key)?.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => Ok(()),
                Err(e) => Err(map_err(e)),
            }
        }
    }
}
