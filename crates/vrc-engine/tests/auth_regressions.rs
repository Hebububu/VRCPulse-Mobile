//! Regressions from the pre-landing review of the auth slice. Each test names the
//! failure it pins down.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use vrc_engine::{AuthError, AuthSession, LoginStep, MemoryStore, Password, SecureStore, StoreError, TwoFactorMethod, VrcClient, SESSION_KEY};
use wiremock::matchers::{header_exists, header_regex, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn session(server: &MockServer, store: Arc<dyn SecureStore>) -> AuthSession {
    AuthSession::new(VrcClient::with_base_url(format!("{}/api/1/", server.uri())).unwrap(), store)
}

fn user_body() -> serde_json::Value {
    json!({ "id": "usr_1", "displayName": "Ari" })
}

/// A store whose writes can be switched to fail, like a locked or broken keychain.
#[derive(Default)]
struct FlakyStore {
    inner: MemoryStore,
    fail_writes: AtomicBool,
}

impl SecureStore for FlakyStore {
    fn load(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.inner.load(key)
    }
    fn save(&self, key: &str, value: &str) -> Result<(), StoreError> {
        if self.fail_writes.load(Ordering::SeqCst) {
            return Err(StoreError::Unavailable("locked".into()));
        }
        self.inner.save(key, value)
    }
    fn delete(&self, key: &str) -> Result<(), StoreError> {
        if self.fail_writes.load(Ordering::SeqCst) {
            return Err(StoreError::Unavailable("locked".into()));
        }
        self.inner.delete(key)
    }
}

/// Mounts a login that answers with a 2FA challenge and a partial auth cookie.
async fn mount_two_factor_login(server: &MockServer, methods: serde_json::Value) {
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header_exists("authorization"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("set-cookie", "auth=partial_1; Path=/")
                .set_body_json(json!({ "requiresTwoFactorAuth": methods })),
        )
        .mount(server)
        .await;
}

// ---- sign-out ----

#[tokio::test]
async fn sign_out_with_locked_store_keeps_the_session_and_reports_it() {
    let server = MockServer::start().await;
    // The server must not be told to log out while the device still holds the cookie.
    Mock::given(method("PUT")).and(path("/api/1/logout")).respond_with(ResponseTemplate::new(200)).expect(0).mount(&server).await;

    let store = Arc::new(FlakyStore::default());
    store.inner.save(SESSION_KEY, "auth=authcookie_1\n").unwrap();
    let s = session(&server, store.clone());
    s.client().set_cookies(vrc_client_cookies("authcookie_1"));
    store.fail_writes.store(true, Ordering::SeqCst);

    assert!(matches!(s.logout().await, Err(AuthError::Store(StoreError::Unavailable(_)))));
    assert!(store.inner.load(SESSION_KEY).unwrap().is_some());
    assert!(s.client().cookies().auth.is_some(), "the in-memory session stays usable for a retry");
}

#[tokio::test]
async fn a_slow_restore_cannot_undo_a_sign_out() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(200).set_body_json(user_body()).set_delay(Duration::from_millis(300)))
        .mount(&server)
        .await;
    Mock::given(method("PUT")).and(path("/api/1/logout")).respond_with(ResponseTemplate::new(200)).mount(&server).await;

    let store: Arc<MemoryStore> = Arc::default();
    store.save(SESSION_KEY, "auth=authcookie_1\n").unwrap();
    let s = Arc::new(session(&server, store.clone()));

    let restoring = tokio::spawn({
        let s = s.clone();
        async move { s.resume().await }
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    s.logout().await.unwrap();
    let _ = restoring.await.unwrap();

    assert_eq!(store.load(SESSION_KEY).unwrap(), None, "sign-out must win over an older restore");
    assert!(s.client().cookies().is_empty());
}

// ---- restore ----

#[tokio::test]
async fn transient_errors_on_restore_keep_the_saved_session() {
    for status in [500u16, 403] {
        let server = MockServer::start().await;
        Mock::given(method("GET")).and(path("/api/1/auth/user")).respond_with(ResponseTemplate::new(status)).mount(&server).await;

        let store: Arc<MemoryStore> = Arc::default();
        store.save(SESSION_KEY, "auth=authcookie_1\ntwoFactorAuth=tfa_1\n").unwrap();

        let err = session(&server, store.clone()).resume().await.unwrap_err();
        assert!(matches!(err, AuthError::Server(_)), "status {status}: {err:?}");
        assert!(store.load(SESSION_KEY).unwrap().unwrap().contains("auth=authcookie_1"), "status {status} wiped the session");
    }
}

// ---- login and second factor ----

#[tokio::test]
async fn a_storage_failure_after_login_still_signs_in() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(200).insert_header("set-cookie", "auth=authcookie_1").set_body_json(user_body()))
        .mount(&server)
        .await;

    let store = Arc::new(FlakyStore::default());
    store.fail_writes.store(true, Ordering::SeqCst);
    match session(&server, store).login("ari", Password::new("pw")).await.unwrap() {
        LoginStep::SignedIn(signed) => assert!(!signed.persisted),
        other => panic!("expected sign-in, got {other:?}"),
    }
}

#[tokio::test]
async fn retrying_after_a_profile_failure_does_not_resend_the_code() {
    let server = MockServer::start().await;
    mount_two_factor_login(&server, json!(["otp"])).await;
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/otp/verify"))
        .respond_with(ResponseTemplate::new(200).insert_header("set-cookie", "twoFactorAuth=tfa_1").set_body_json(json!({ "verified": true })))
        .expect(1)
        .mount(&server)
        .await;
    // First profile fetch after the verify fails, the retry succeeds.
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header_regex("cookie", "twoFactorAuth=tfa_1"))
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header_regex("cookie", "twoFactorAuth=tfa_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(user_body()))
        .with_priority(2)
        .mount(&server)
        .await;

    let s = session(&server, Arc::new(MemoryStore::default()));
    s.login("ari", Password::new("pw")).await.unwrap();
    assert!(s.verify_two_factor(&TwoFactorMethod::Otp, "abcd-1234").await.is_err());
    let signed = s.verify_two_factor(&TwoFactorMethod::Otp, "abcd-1234").await.unwrap();
    assert_eq!(signed.user.id, "usr_1");
}

#[tokio::test]
async fn an_expired_challenge_is_session_expired_not_a_wrong_code() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/totp/verify"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({ "error": { "message": "Missing Credentials" } })))
        .mount(&server)
        .await;
    let err = session(&server, Arc::new(MemoryStore::default())).verify_two_factor(&TwoFactorMethod::Totp, "123456").await.unwrap_err();
    assert_eq!(err, AuthError::SessionExpired);
}

#[tokio::test]
async fn rejected_codes_save_nothing_for_every_method() {
    let cases = [
        (TwoFactorMethod::Totp, "totp", ResponseTemplate::new(200).set_body_json(json!({ "verified": false }))),
        (TwoFactorMethod::EmailOtp, "emailotp", ResponseTemplate::new(400).set_body_json(json!({ "error": { "message": "bad code" } }))),
        (TwoFactorMethod::Otp, "otp", ResponseTemplate::new(200).set_body_json(json!({ "verified": false }))),
    ];
    for (m, segment, reply) in cases {
        let server = MockServer::start().await;
        mount_two_factor_login(&server, json!([m.as_wire()])).await;
        Mock::given(method("POST")).and(path(format!("/api/1/auth/twofactorauth/{segment}/verify"))).respond_with(reply).mount(&server).await;

        let store: Arc<MemoryStore> = Arc::default();
        let s = session(&server, store.clone());
        s.login("ari", Password::new("pw")).await.unwrap();
        let generation = s.generation();
        assert!(matches!(s.verify_two_factor(&m, "000000").await, Err(AuthError::CodeRejected(_))), "{segment}");
        assert_eq!(store.load(SESSION_KEY).unwrap(), None, "{segment}");
        assert_eq!(s.generation(), generation, "{segment}");
    }
}

#[tokio::test]
async fn accepted_codes_save_both_cookies_for_totp_and_recovery() {
    for (m, segment) in [(TwoFactorMethod::Totp, "totp"), (TwoFactorMethod::Otp, "otp")] {
        let server = MockServer::start().await;
        mount_two_factor_login(&server, json!([m.as_wire()])).await;
        Mock::given(method("POST"))
            .and(path(format!("/api/1/auth/twofactorauth/{segment}/verify")))
            .respond_with(ResponseTemplate::new(200).insert_header("set-cookie", "twoFactorAuth=tfa_1").set_body_json(json!({ "verified": true })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/1/auth/user"))
            .and(header_regex("cookie", "twoFactorAuth=tfa_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(user_body()))
            .mount(&server)
            .await;

        let store: Arc<MemoryStore> = Arc::default();
        let s = session(&server, store.clone());
        s.login("ari", Password::new("pw")).await.unwrap();
        s.verify_two_factor(&m, "123456").await.unwrap();
        let saved = store.load(SESSION_KEY).unwrap().unwrap();
        assert!(saved.contains("auth=partial_1") && saved.contains("twoFactorAuth=tfa_1"), "{segment}: {saved}");
    }
}

#[tokio::test]
async fn abandoning_two_factor_then_logging_in_again_drops_the_partial_cookie() {
    let server = MockServer::start().await;
    // Any request that still carries the first partial cookie fails the test.
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header_regex("cookie", "auth=partial_1"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .with_priority(1)
        .mount(&server)
        .await;
    mount_two_factor_login(&server, json!(["totp"])).await;

    let s = session(&server, Arc::new(MemoryStore::default()));
    s.login("ari", Password::new("pw")).await.unwrap();
    assert!(matches!(s.login("ari", Password::new("pw")).await.unwrap(), LoginStep::NeedsTwoFactor(_)));
}

fn vrc_client_cookies(auth: &str) -> vrc_engine::SessionCookies {
    let mut c = vrc_engine::SessionCookies::default();
    c.absorb_set_cookie(&format!("auth={auth}"));
    c
}

#[tokio::test]
async fn an_accepted_code_without_a_session_restarts_instead_of_looping() {
    let server = MockServer::start().await;
    // Login challenge sets no auth cookie this time on the verify path: simulate the
    // server clearing it with the verify reply.
    mount_two_factor_login(&server, json!(["totp"])).await;
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/totp/verify"))
        .respond_with(ResponseTemplate::new(200).insert_header("set-cookie", "auth=; Max-Age=0").set_body_json(json!({ "verified": true })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(200).set_body_json(user_body()))
        .mount(&server)
        .await;

    let s = session(&server, Arc::new(MemoryStore::default()));
    s.login("ari", Password::new("pw")).await.unwrap();
    assert_eq!(s.verify_two_factor(&TwoFactorMethod::Totp, "123456").await.unwrap_err(), AuthError::SessionExpired);
}

// ---- error kinds the app translates ----

#[tokio::test]
async fn an_unreadable_reply_is_unexpected_not_a_server_message() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(200).insert_header("set-cookie", "auth=authcookie_1").set_body_string("{ not json"))
        .mount(&server)
        .await;

    let err = session(&server, Arc::new(MemoryStore::default())).login("ari", Password::new("pw")).await.unwrap_err();
    assert_eq!(err, AuthError::Unexpected);
}

#[tokio::test]
async fn a_sign_in_without_a_session_cookie_is_no_session() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(200).set_body_json(user_body()))
        .mount(&server)
        .await;

    let err = session(&server, Arc::new(MemoryStore::default())).login("ari", Password::new("pw")).await.unwrap_err();
    assert_eq!(err, AuthError::NoSession);
}
