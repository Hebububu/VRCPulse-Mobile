use std::sync::Arc;

use serde_json::{json, Value};
use vrc_engine::{AuthError, AuthSession, MemoryStore, VrcClient};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn session(server: &MockServer) -> AuthSession {
    AuthSession::new(VrcClient::with_base_url(format!("{}/api/1/", server.uri())).unwrap(), Arc::new(MemoryStore::default()))
}

fn page(start: usize, count: usize) -> Value {
    Value::Array(
        (start..start + count)
            .map(|i| json!({ "id": format!("usr_{i}"), "displayName": format!("F{i}"), "status": "active", "location": "private" }))
            .collect(),
    )
}

#[tokio::test]
async fn pages_until_a_short_page() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user/friends"))
        .and(query_param("offline", "false"))
        .and(query_param("n", "100"))
        .and(query_param("offset", "0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(0, 100)))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user/friends"))
        .and(query_param("offset", "100"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(100, 7)))
        .expect(1)
        .mount(&server)
        .await;

    let online = session(&server).friends_online().await.unwrap();
    assert_eq!(online.friends.len(), 107);
    assert!(!online.truncated);
    assert_eq!(online.friends[106].id, "usr_106");
}

#[tokio::test]
async fn stops_at_the_page_cap_and_says_so() {
    let server = MockServer::start().await;
    // Every page is full: a misbehaving server must not loop forever.
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user/friends"))
        .respond_with(move |req: &wiremock::Request| {
            let offset: usize = req.url.query_pairs().find(|(k, _)| k == "offset").unwrap().1.parse().unwrap();
            ResponseTemplate::new(200).set_body_json(page(offset, 100))
        })
        .expect(u64::from(vrc_engine::MAX_PAGES))
        .mount(&server)
        .await;

    let online = session(&server).friends_online().await.unwrap();
    assert!(online.truncated);
    assert_eq!(online.friends.len(), 2000);
}

#[tokio::test]
async fn unauthorized_is_session_expired() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user/friends"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({ "error": { "message": "Missing Credentials", "status_code": 401 } })))
        .mount(&server)
        .await;
    assert_eq!(session(&server).friends_online().await, Err(AuthError::SessionExpired));
}

#[tokio::test]
async fn forbidden_is_not_session_expiry() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/auth/user/friends"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({ "error": { "message": "Forbidden", "status_code": 403 } })))
        .mount(&server)
        .await;
    let err = session(&server).friends_online().await.unwrap_err();
    assert!(matches!(err, AuthError::Server(_)), "{err:?}");
}
