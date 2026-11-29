//! Host ports: what the engine needs from the platform. Each host (Dioxus UI, Android
//! service, iOS background task) supplies its own implementation.

use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// The store exists but can't be read right now (for example an iPhone not yet
    /// unlocked since boot). Never treated as an expired session.
    #[error("secure storage is unavailable: {0}")]
    Unavailable(String),
    #[error("secure storage failed: {0}")]
    Failed(String),
}

/// Small secrets that must survive restarts: iOS Keychain
/// (`AfterFirstUnlockThisDeviceOnly`), Android Keystore-wrapped file, OS credential
/// store on desktop. Calls are short and blocking.
pub trait SecureStore: Send + Sync {
    fn load(&self, key: &str) -> Result<Option<String>, StoreError>;
    fn save(&self, key: &str, value: &str) -> Result<(), StoreError>;
    fn delete(&self, key: &str) -> Result<(), StoreError>;
}

/// In-memory store: tests, and platforms whose real shim isn't built yet. Nothing
/// survives a restart.
#[derive(Default)]
pub struct MemoryStore(Mutex<HashMap<String, String>>);

impl SecureStore for MemoryStore {
    fn load(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self.0.lock().expect("store lock").get(key).cloned())
    }

    fn save(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.0.lock().expect("store lock").insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), StoreError> {
        self.0.lock().expect("store lock").remove(key);
        Ok(())
    }
}
