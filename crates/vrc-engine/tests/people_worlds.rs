use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use vrc_engine::{AuthError, AuthSession, MemoryStore, VrcClient};
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn session(server: &MockServer) -> Arc<AuthSession> {
    let client = VrcClient::with_base_url(format!("{}/api/1/", server.uri())).unwrap().with_retry_base(Duration::from_millis(1));
    Arc::new(AuthSession::new(client, Arc::new(MemoryStore::default())))
}

#[tokio::test]
async fn user_found() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/users/usr_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "usr_1", "displayName": "Alice", "date_joined": "2019-03-14" })))
        .expect(1)
        .mount(&server)
        .await;
    let user = session(&server).user("usr_1").await.unwrap().unwrap();
    assert_eq!((user.display_name.as_str(), user.date_joined.as_str()), ("Alice", "2019-03-14"));
}

#[tokio::test]
async fn missing_user_is_none_not_an_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/users/usr_gone"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "error": { "message": "User not found", "status_code": 404 } })))
        .mount(&server)
        .await;
    assert_eq!(session(&server).user("usr_gone").await, Ok(None));
}

#[tokio::test]
async fn user_unauthorized_is_session_expired() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/users/usr_1"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({ "error": { "message": "Missing Credentials", "status_code": 401 } })))
        .mount(&server)
        .await;
    assert_eq!(session(&server).user("usr_1").await, Err(AuthError::SessionExpired));
}

#[tokio::test]
async fn worlds_report_each_id_separately() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/1/worlds/wrld_ok"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "wrld_ok", "name": "The Black Cat" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/worlds/wrld_gone"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "error": { "message": "World not found", "status_code": 404 } })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/1/worlds/wrld_busy"))
        .respond_with(ResponseTemplate::new(429))
        .mount(&server)
        .await;

    let mut results = session(&server).worlds(vec!["wrld_ok".into(), "wrld_gone".into(), "wrld_busy".into()]).await;
    results.sort_by(|a, b| a.0.cmp(&b.0));
    let ids: Vec<&str> = results.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["wrld_busy", "wrld_gone", "wrld_ok"]);
    assert_eq!(results[0].1, Err(AuthError::RateLimited));
    assert!(matches!(results[1].1, Err(AuthError::Server(_))));
    assert_eq!(results[2].1.as_ref().unwrap().name, "The Black Cat");
}

#[tokio::test]
async fn worlds_unauthorized_is_session_expired() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/api/1/worlds/"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let results = session(&server).worlds(vec!["wrld_a".into()]).await;
    assert_eq!(results, vec![("wrld_a".to_string(), Err(AuthError::SessionExpired))]);
}

#[tokio::test]
async fn at_most_three_world_lookups_run_at_once() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/api/1/worlds/"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(200)).set_body_json(json!({ "id": "wrld_x", "name": "W" })))
        .expect(6)
        .mount(&server)
        .await;
    let ids: Vec<String> = (0..6).map(|i| format!("wrld_{i}")).collect();
    let started = Instant::now();
    let results = session(&server).worlds(ids).await;
    let elapsed = started.elapsed();
    assert_eq!(results.len(), 6);
    // 6 lookups of 200 ms: two rounds of 3 take ~400 ms; unbounded would be ~200 ms,
    // one at a time ~1200 ms.
    assert!(elapsed >= Duration::from_millis(380), "too parallel: {elapsed:?}");
    assert!(elapsed < Duration::from_millis(1000), "too serial: {elapsed:?}");
}
