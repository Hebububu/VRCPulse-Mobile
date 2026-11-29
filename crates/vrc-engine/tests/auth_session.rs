use std::sync::Arc;

use serde_json::json;
use vrc_engine::{AuthError, AuthSession, LoginStep, MemoryStore, Password, SecureStore, StoreError, TwoFactorMethod, VrcClient, SESSION_KEY};
use wiremock::matchers::{header, header_exists, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn session(server: &MockServer, store: Arc<dyn SecureStore>) -> AuthSession {
    AuthSession::new(VrcClient::with_base_url(format!("{}/api/1/", server.uri())).unwrap(), store)
}

fn user_body() -> serde_json::Value {
    json!({ "id": "usr_1", "displayName": "Ari", "status": "join me" })
}

#[tokio::test]
async fn two_factor_login_persists_only_cookies_and_resume_restores_it() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header_exists("authorization"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("set-cookie", "auth=authcookie_1; Path=/")
                .set_body_json(json!({ "requiresTwoFactorAuth": ["emailOtp"] })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/emailotp/verify"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("set-cookie", "twoFactorAuth=tfa_1; Path=/")
                .set_body_json(json!({ "verified": true })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header("cookie", "auth=authcookie_1; twoFactorAuth=tfa_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(user_body()))
        .mount(&server)
        .await;

    let store: Arc<MemoryStore> = Arc::default();
    let s = session(&server, store.clone());

    let step = s.login("ari", Password::new("hunter2")).await.unwrap();
    assert_eq!(step, LoginStep::NeedsTwoFactor(vec![TwoFactorMethod::EmailOtp]));
    assert_eq!(store.load(SESSION_KEY).unwrap(), None, "nothing saved before the second factor");

    let signed = s.verify_two_factor(&TwoFactorMethod::EmailOtp, "123456").await.unwrap();
    assert_eq!(signed.user.display_name, "Ari");
    assert!(signed.persisted);
    let saved = store.load(SESSION_KEY).unwrap().unwrap();
    assert!(saved.contains("authcookie_1") && saved.contains("tfa_1"));
    assert!(!saved.contains("hunter2"), "password must never be stored");

    // A fresh process restores the session from the store alone.
    let resumed = session(&server, store.clone()).resume().await.unwrap();
    assert_eq!(resumed.unwrap().id, "usr_1");
}

#[tokio::test]
async fn expired_session_signs_out_but_keeps_remembered_device() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({ "error": { "message": "Missing Credentials" } })))
        .mount(&server)
        .await;

    let store: Arc<MemoryStore> = Arc::default();
    store.save(SESSION_KEY, "auth=old\ntwoFactorAuth=tfa_1\n").unwrap();

    assert_eq!(session(&server, store.clone()).resume().await.unwrap(), None);
    assert_eq!(store.load(SESSION_KEY).unwrap().as_deref(), Some("twoFactorAuth=tfa_1\n"));
}

#[tokio::test]
async fn nothing_stored_means_signed_out_without_a_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(500)).expect(0).mount(&server).await;
    assert_eq!(session(&server, Arc::new(MemoryStore::default())).resume().await.unwrap(), None);
}

struct LockedStore;
impl SecureStore for LockedStore {
    fn load(&self, _: &str) -> Result<Option<String>, StoreError> {
        Err(StoreError::Unavailable("before first unlock".into()))
    }
    fn save(&self, _: &str, _: &str) -> Result<(), StoreError> {
        Err(StoreError::Unavailable("before first unlock".into()))
    }
    fn delete(&self, _: &str) -> Result<(), StoreError> {
        Err(StoreError::Unavailable("before first unlock".into()))
    }
}

#[tokio::test]
async fn locked_store_is_its_own_error_not_session_expiry() {
    let server = MockServer::start().await;
    let err = session(&server, Arc::new(LockedStore)).resume().await.unwrap_err();
    assert!(matches!(err, AuthError::Store(StoreError::Unavailable(_))));
    assert_ne!(err, AuthError::SessionExpired);
}

#[tokio::test]
async fn wrong_password_and_passkey_only_accounts() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header("authorization", "Basic YmFkOnB3")) // "bad:pw"
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({ "error": { "message": "Invalid Username/Email or Password" } })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "requiresTwoFactorAuth": ["passkey"] })))
        .mount(&server)
        .await;

    let s = session(&server, Arc::new(MemoryStore::default()));
    assert_eq!(
        s.login("bad", Password::new("pw")).await.unwrap_err(),
        AuthError::InvalidCredentials("Invalid Username/Email or Password".into())
    );
    assert_eq!(
        s.login("ari", Password::new("pw")).await.unwrap_err(),
        AuthError::UnsupportedTwoFactor(vec!["passkey".into()])
    );
}

#[tokio::test]
async fn logout_clears_store_and_bumps_generation() {
    let server = MockServer::start().await;
    Mock::given(method("PUT")).and(path("/api/1/logout")).respond_with(ResponseTemplate::new(200)).mount(&server).await;

    let store: Arc<MemoryStore> = Arc::default();
    store.save(SESSION_KEY, "auth=a\n").unwrap();
    let s = session(&server, store.clone());
    let before = s.generation();
    s.logout().await.unwrap();
    assert_eq!(store.load(SESSION_KEY).unwrap(), None);
    assert!(s.generation() > before);
}
