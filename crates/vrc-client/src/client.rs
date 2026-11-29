use std::sync::Mutex;
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, COOKIE, SET_COOKIE};
use reqwest::StatusCode;
use serde_json::Value;
use vrc_protocol::auth::{self, LoginReply, TwoFactorMethod};
use vrc_protocol::{error::error_message, CurrentUser, Method, Request};

use crate::cookies::SessionCookies;
use crate::error::ClientError;
use crate::secrets::{Password, PipelineToken};

/// Honest User-Agent with contact info, as VRChat asks of third-party clients
/// (design doc premise 5). Sent on every request.
pub const USER_AGENT: &str = concat!(
    "VRCPulse/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/Hebububu/VRCPulse-Mobile)"
);

/// 429 policy: wait 500 ms, then 1 s, then give up.
const RETRY_BASE: Duration = Duration::from_millis(500);
const MAX_RETRIES: u32 = 2;

/// HTTP client for the VRChat API. Holds the session cookies; cheap to share behind an
/// `Arc`. Cookie state lives in a short-lived lock that is never held across `.await`.
pub struct VrcClient {
    http: reqwest::Client,
    base_url: String,
    cookies: Mutex<SessionCookies>,
    retry_base: Duration,
}

impl VrcClient {
    /// Client for the live API.
    pub fn new() -> Result<Self, ClientError> {
        Self::with_base_url(vrc_protocol::API_BASE)
    }

    /// Client for another base URL (tests point this at a mock server).
    pub fn with_base_url(base_url: impl Into<String>) -> Result<Self, ClientError> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| ClientError::Network(e.to_string()))?;
        let mut base_url = base_url.into();
        if !base_url.ends_with('/') {
            base_url.push('/');
        }
        Ok(Self { http, base_url, cookies: Mutex::new(SessionCookies::default()), retry_base: RETRY_BASE })
    }

    /// Shortens the 429 wait (tests only need the shape, not the delay).
    pub fn with_retry_base(mut self, base: Duration) -> Self {
        self.retry_base = base;
        self
    }

    pub fn cookies(&self) -> SessionCookies {
        self.cookies.lock().expect("cookie lock").clone()
    }

    pub fn set_cookies(&self, cookies: SessionCookies) {
        *self.cookies.lock().expect("cookie lock") = cookies;
    }

    /// Drops the `auth` cookie but keeps `twoFactorAuth`, so a fresh login on a
    /// remembered device can skip the second factor.
    pub fn clear_auth_cookie(&self) {
        self.cookies.lock().expect("cookie lock").auth = None;
    }

    // ---- auth calls (design doc §2) ----

    /// `GET auth/user` with Basic credentials.
    pub async fn login(&self, username: &str, password: &Password) -> Result<LoginReply, ClientError> {
        let basic = auth::basic_auth_header(username, password.expose());
        let body = self.send_with(&auth::current_user(), Some(basic)).await?;
        auth::parse_login_reply(body).map_err(|e| ClientError::Decode(e.to_string()))
    }

    /// Posts a second-factor code. `Ok(false)` means VRChat answered but rejected it.
    pub async fn verify_two_factor(&self, method: &TwoFactorMethod, code: &str) -> Result<bool, ClientError> {
        let req = auth::verify_two_factor(method, code)
            .ok_or_else(|| ClientError::Decode(format!("unsupported 2FA method {}", method.as_wire())))?;
        match self.send(&req).await {
            Ok(body) => Ok(auth::parse_verify_reply(&body)),
            // A wrong code comes back as 400 on some methods; it is not a session failure.
            Err(ClientError::Api { status: 400, .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// `GET auth/user` with the stored cookies. A 2FA challenge here means the session
    /// is not fully signed in, which is reported as `AuthFailure`.
    pub async fn current_user(&self) -> Result<CurrentUser, ClientError> {
        match auth::parse_login_reply(self.send(&auth::current_user()).await?) {
            Ok(LoginReply::Authenticated(user)) => Ok(*user),
            Ok(LoginReply::TwoFactorRequired(_)) => Err(ClientError::AuthFailure("two-factor verification required".into())),
            Err(e) => Err(ClientError::Decode(e.to_string())),
        }
    }

    /// `GET auth`: the WebSocket pipeline token (not the auth cookie).
    pub async fn pipeline_token(&self) -> Result<PipelineToken, ClientError> {
        let body = self.send(&auth::auth_token()).await?;
        auth::parse_auth_token(&body)
            .map(PipelineToken::new)
            .ok_or_else(|| ClientError::AuthFailure("session has no pipeline token".into()))
    }

    /// `PUT logout`, then forgets both cookies locally whatever the server said.
    pub async fn logout(&self) -> Result<(), ClientError> {
        let result = self.send(&auth::logout()).await.map(|_| ());
        self.set_cookies(SessionCookies::default());
        result
    }

    // ---- transport ----

    pub async fn send(&self, req: &Request) -> Result<Value, ClientError> {
        self.send_with(req, None).await
    }

    async fn send_with(&self, req: &Request, authorization: Option<String>) -> Result<Value, ClientError> {
        let mut attempt = 0;
        loop {
            let response = self.build(req, authorization.as_deref())?.send().await.map_err(network_error)?;
            self.absorb_cookies(response.headers());
            let status = response.status();

            if status == StatusCode::TOO_MANY_REQUESTS {
                if attempt >= MAX_RETRIES {
                    return Err(ClientError::RateLimited);
                }
                tokio::time::sleep(self.retry_base * 2u32.pow(attempt)).await;
                attempt += 1;
                continue;
            }

            let text = response.text().await.map_err(network_error)?;
            let body: Value = if text.trim().is_empty() {
                Value::Null
            } else {
                match serde_json::from_str(&text) {
                    Ok(v) => v,
                    Err(_) if status.is_success() => return Err(ClientError::Decode("body is not JSON".into())),
                    Err(_) => Value::Null,
                }
            };

            if status.is_success() {
                return Ok(body);
            }
            let message = error_message(&body).unwrap_or_else(|| status.canonical_reason().unwrap_or("error").to_string());
            return Err(match status {
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => ClientError::AuthFailure(message),
                _ => ClientError::Api { status: status.as_u16(), message },
            });
        }
    }

    fn build(&self, req: &Request, authorization: Option<&str>) -> Result<reqwest::RequestBuilder, ClientError> {
        let url = format!("{}{}", self.base_url, req.path.trim_start_matches('/'));
        let method = match req.method {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Delete => reqwest::Method::DELETE,
        };
        let mut builder = self.http.request(method, url).query(&req.query);
        if let Some(body) = &req.body {
            builder = builder.json(body);
        }
        if let Some(value) = authorization {
            builder = builder.header(AUTHORIZATION, sensitive(value)?);
        }
        if let Some(cookie) = self.cookies().header_value() {
            builder = builder.header(COOKIE, sensitive(&cookie)?);
        }
        Ok(builder)
    }

    fn absorb_cookies(&self, headers: &HeaderMap) {
        let mut cookies = self.cookies.lock().expect("cookie lock");
        for value in headers.get_all(SET_COOKIE) {
            if let Ok(s) = value.to_str() {
                cookies.absorb_set_cookie(s);
            }
        }
    }
}

/// Header value flagged sensitive so reqwest/hyper never print it.
fn sensitive(value: &str) -> Result<HeaderValue, ClientError> {
    let mut v = HeaderValue::from_str(value).map_err(|_| ClientError::Decode("credential has invalid characters".into()))?;
    v.set_sensitive(true);
    Ok(v)
}

/// reqwest errors can include the URL; ours never carry secrets in the URL for REST,
/// but strip it anyway so the WS query-token rule (R2) holds for every error path.
fn network_error(e: reqwest::Error) -> ClientError {
    ClientError::Network(e.without_url().to_string())
}
