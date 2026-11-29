//! Exercises the real reqwest path against a local mock server (design doc R3).

use std::time::Duration;

use serde_json::json;
use vrc_client::{ClientError, Password, VrcClient, USER_AGENT};
use vrc_protocol::{LoginReply, TwoFactorMethod};
use wiremock::matchers::{body_json, header, header_exists, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> VrcClient {
    VrcClient::with_base_url(format!("{}/api/1/", server.uri()))
        .unwrap()
        .with_retry_base(Duration::from_millis(1))
}

#[tokio::test]
async fn login_two_factor_then_cookie_session() {
    let server = MockServer::start().await;

    // Login with Basic credentials → 2FA challenge and a partial auth cookie.
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header_exists("authorization"))
        .and(header("user-agent", USER_AGENT))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("set-cookie", "auth=authcookie_partial; Path=/; HttpOnly")
                .set_body_json(json!({ "requiresTwoFactorAuth": ["totp", "otp"] })),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;

    // Verify must carry the auth cookie and sets twoFactorAuth.
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/totp/verify"))
        .and(header("cookie", "auth=authcookie_partial"))
        .and(body_json(json!({ "code": "123456" })))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("set-cookie", "twoFactorAuth=tfa_1; Path=/; HttpOnly")
                .set_body_json(json!({ "verified": true })),
        )
        .mount(&server)
        .await;

    // Current user with both cookies.
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .and(header("cookie", "auth=authcookie_partial; twoFactorAuth=tfa_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "usr_1", "displayName": "Ari" })))
        .mount(&server)
        .await;

    let c = client(&server);
    let reply = c.login("ari", &Password::new("pw")).await.unwrap();
    assert_eq!(reply, LoginReply::TwoFactorRequired(vec![TwoFactorMethod::Totp, TwoFactorMethod::Otp]));

    assert!(c.verify_two_factor(&TwoFactorMethod::Totp, "123456").await.unwrap());
    let user = c.current_user().await.unwrap();
    assert_eq!(user.display_name, "Ari");

    let cookies = c.cookies();
    assert_eq!(cookies.auth.unwrap().expose(), "authcookie_partial");
    assert_eq!(cookies.two_factor.unwrap().expose(), "tfa_1");
}

#[tokio::test]
async fn wrong_password_is_auth_failure_with_vrchat_message() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user"))
        .respond_with(ResponseTemplate::new(401).set_body_json(
            json!({ "error": { "message": "\"Invalid Username/Email or Password\"", "status_code": 401 } }),
        ))
        .mount(&server)
        .await;

    let err = client(&server).login("ari", &Password::new("bad")).await.unwrap_err();
    assert_eq!(err, ClientError::AuthFailure("Invalid Username/Email or Password".into()));
}

#[tokio::test]
async fn wrong_code_is_false_not_an_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/emailotp/verify"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({ "error": { "message": "bad code" } })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/totp/verify"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "verified": false })))
        .mount(&server)
        .await;

    let c = client(&server);
    assert!(!c.verify_two_factor(&TwoFactorMethod::EmailOtp, "000000").await.unwrap());
    assert!(!c.verify_two_factor(&TwoFactorMethod::Totp, "000000").await.unwrap());
}

#[tokio::test]
async fn rate_limit_retries_then_succeeds_or_gives_up() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth"))
        .respond_with(ResponseTemplate::new(429))
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "token": "tok" })))
        .mount(&server)
        .await;

    let c = client(&server);
    assert_eq!(c.pipeline_token().await.unwrap().expose(), "tok");

    let limited = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(429)).expect(3).mount(&limited).await;
    assert_eq!(client(&limited).pipeline_token().await.unwrap_err(), ClientError::RateLimited);
}

#[tokio::test]
async fn logout_forgets_cookies_even_if_server_fails() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/api/1/logout"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let c = client(&server);
    let mut cookies = vrc_client::SessionCookies::default();
    cookies.absorb_set_cookie("auth=authcookie_1");
    c.set_cookies(cookies);
    assert!(c.logout().await.is_err());
    assert!(c.cookies().is_empty());
}

#[tokio::test]
async fn redirects_are_not_followed_so_codes_never_leave_the_api_host() {
    let other = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).insert_header("set-cookie", "auth=evil").set_body_json(json!({ "verified": true }))).expect(0).mount(&other).await;

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/1/auth/twofactorauth/otp/verify"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", format!("{}/steal", other.uri()).as_str()))
        .mount(&server)
        .await;

    let c = client(&server);
    assert!(c.verify_two_factor(&TwoFactorMethod::Otp, "abcd-1234").await.is_err());
    assert!(c.cookies().auth.is_none());
}

#[tokio::test]
async fn forbidden_is_a_server_error_not_an_auth_failure() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/1/auth/user")).respond_with(ResponseTemplate::new(403).set_body_string("<html>blocked</html>")).mount(&server).await;
    assert!(matches!(client(&server).current_user().await.unwrap_err(), ClientError::Api { status: 403, .. }));
}
