//! Platform implementations of `vrc_engine::SecureStore`.
//!
//! - Windows / macOS: the OS credential store (Credential Manager / Keychain) via
//!   `keyring`, so desktop dev builds stay signed in across restarts.
//! - Android: an AES-GCM key in Android Keystore encrypts a file in app storage
//!   (`android_keystore.rs`).
//! - iOS / other: in-memory for now, so the session lasts until the app closes. The
//!   Keychain (`AfterFirstUnlockThisDeviceOnly`) shim is still to come.

use std::sync::Arc;

use vrc_engine::SecureStore;

#[cfg(target_os = "android")]
mod android_keystore;

#[cfg(target_os = "android")]
pub(crate) use android_keystore::files_dir;

pub fn platform_store() -> Arc<dyn SecureStore> {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        Arc::new(keyring_store::KeyringStore)
    }
    #[cfg(target_os = "android")]
    {
        Arc::new(android_keystore::AndroidKeystoreStore::default())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        Arc::new(vrc_engine::MemoryStore::default())
    }
}

/// On-disk layout of one encrypted value: `iv_len (1 byte) | iv | ciphertext`.
#[cfg(any(target_os = "android", test))]
mod blob {
    pub fn encode(iv: &[u8], cipher_text: &[u8]) -> Option<Vec<u8>> {
        let len = u8::try_from(iv.len()).ok()?;
        let mut out = Vec::with_capacity(1 + iv.len() + cipher_text.len());
        out.push(len);
        out.extend_from_slice(iv);
        out.extend_from_slice(cipher_text);
        Some(out)
    }

    /// `None` when the bytes can't hold a non-empty IV and some ciphertext.
    pub fn decode(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
        let (&len, rest) = bytes.split_first()?;
        let len = usize::from(len);
        if len == 0 || rest.len() <= len {
            return None;
        }
        Some(rest.split_at(len))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn round_trips() {
            let iv = [7u8; 12];
            let sealed = encode(&iv, b"cipher").unwrap();
            assert_eq!(sealed[0], 12);
            assert_eq!(decode(&sealed), Some((&iv[..], &b"cipher"[..])));
        }

        #[test]
        fn rejects_truncated_or_empty_files() {
            assert_eq!(decode(&[]), None);
            assert_eq!(decode(&[0, 1, 2]), None, "zero-length IV");
            assert_eq!(decode(&[12, 1, 2, 3]), None, "shorter than its IV");
            assert_eq!(decode(&[2, 1, 2]), None, "IV but no ciphertext");
        }

        #[test]
        fn refuses_oversized_iv() {
            assert_eq!(encode(&[0u8; 256], b"x"), None);
        }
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
