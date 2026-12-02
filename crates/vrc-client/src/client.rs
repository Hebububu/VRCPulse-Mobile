use std::sync::Mutex;
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, COOKIE, SET_COOKIE};
use reqwest::StatusCode;
use serde_json::Value;
use tokio::sync::watch;
use tokio::time::Instant;
use vrc_protocol::auth::{self, LoginReply, TwoFactorMethod};
use vrc_protocol::{error::error_message, friends, user, world, CurrentUser, Method, Request, User, World};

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
/// Longest `Retry-After` we wait out inside one call.
const MAX_RETRY_WAIT: Duration = Duration::from_secs(5);
/// Largest response body we accept. Auth payloads are a few KB.
const MAX_BODY: usize = 4 * 1024 * 1024;

/// HTTP client for the VRChat API. Holds the session cookies; cheap to share behind an
/// `Arc`. Cookie state lives in a short-lived lock that is never held across `.await`.
pub struct VrcClient {
    http: reqwest::Client,
    base_url: String,
    session: Mutex<HttpSession>,
    retry_base: Duration,
}

#[derive(Default)]
struct HttpSession {
    cookies: SessionCookies,
    generation: watch::Sender<u64>,
    retry_at: Option<Instant>,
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
            // Never follow redirects: a 307/308 would replay a 2FA code to wherever it
            // points, and cookies from that host would be taken as VRChat's.
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| ClientError::Network(e.to_string()))?;
        let mut base_url = base_url.into();
        if !base_url.ends_with('/') {
            base_url.push('/');
        }
        Ok(Self { http, base_url, session: Mutex::new(HttpSession::default()), retry_base: RETRY_BASE })
    }

    /// Shortens the 429 wait (tests only need the shape, not the delay).
    pub fn with_retry_base(mut self, base: Duration) -> Self {
        self.retry_base = base;
        self
    }

    pub fn cookies(&self) -> SessionCookies {
        self.session.lock().expect("session lock").cookies.clone()
    }

    pub fn set_cookies(&self, cookies: SessionCookies) {
        let mut session = self.session.lock().expect("session lock");
        session.cookies = cookies;
        session.generation.send_modify(|generation| *generation += 1);
        session.retry_at = None;
    }

    /// Drops the `auth` cookie but keeps `twoFactorAuth`, so a fresh login on a
    /// remembered device can skip the second factor.
    pub fn clear_auth_cookie(&self) {
        let mut session = self.session.lock().expect("session lock");
        session.cookies.auth = None;
        session.generation.send_modify(|generation| *generation += 1);
        session.retry_at = None;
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

    // ---- friends ----

    /// One page of `GET auth/user/friends` with the session cookies.
    pub async fn friends_page(&self, offline: bool, n: u32, offset: u32) -> Result<friends::FriendsPage, ClientError> {
        let body = self.send(&friends::friends_page(offline, n, offset)).await?;
        friends::parse_friends_page(&body).ok_or_else(|| ClientError::Decode("friends list is not an array".into()))
    }

    // ---- users and worlds ----

    /// `GET users/{id}`. A missing user is `Api { status: 404, .. }`.
    pub async fn get_user(&self, id: &str) -> Result<User, ClientError> {
        let body = self.send(&user::user(id)).await?;
        user::parse_user(&body).ok_or_else(|| ClientError::Decode("user is not an object with an id".into()))
    }

    /// `GET worlds/{id}`. A missing world is `Api { status: 404, .. }`.
    pub async fn get_world(&self, id: &str) -> Result<World, ClientError> {
        let body = self.send(&world::world(id)).await?;
        world::parse_world(&body).ok_or_else(|| ClientError::Decode("world is not an object with an id".into()))
    }

    // ---- transport ----

    pub async fn send(&self, req: &Request) -> Result<Value, ClientError> {
        self.send_with(req, None).await
    }

    async fn send_with(&self, req: &Request, authorization: Option<String>) -> Result<Value, ClientError> {
        let (generation, mut changes) = {
            let session = self.session.lock().expect("session lock");
            let generation = *session.generation.borrow();
            (generation, session.generation.subscribe())
        };
        let mut attempt = 0;
        let wait_until = Instant::now() + MAX_RETRY_WAIT;
        loop {
            let request = {
                let session = self.session.lock().expect("session lock");
                if *session.generation.borrow() != generation {
                    return Err(ClientError::SessionChanged);
                }
                let wait = session.retry_at.map_or(Duration::ZERO, |at| at.saturating_duration_since(Instant::now()));
                if wait.is_zero() {
                    Ok(self.build(req, authorization.as_deref(), &session.cookies)?)
                } else {
                    Err(wait)
                }
            };
            let request = match request {
                Ok(request) => request,
                Err(wait) if wait > wait_until.saturating_duration_since(Instant::now()) => {
                    return Err(retry_after_error(wait));
                }
                Err(wait) => {
                    if tokio::time::timeout(wait, changes.changed()).await.is_ok() {
                        return Err(ClientError::SessionChanged);
                    }
                    continue;
                }
            };
            let mut response = request.send().await.map_err(network_error)?;
            let status = response.status();

            let retry = status == StatusCode::TOO_MANY_REQUESTS;
            let server_wait = retry.then(|| retry_after(response.headers())).flatten();
            {
                let mut session = self.session.lock().expect("session lock");
                if *session.generation.borrow() != generation {
                    return Err(ClientError::SessionChanged);
                }
                for value in response.headers().get_all(SET_COOKIE) {
                    if let Ok(value) = value.to_str() {
                        session.cookies.absorb_set_cookie(value);
                    }
                }
                if retry {
                    let backoff = self.retry_base * 2u32.pow(attempt);
                    let wait = server_wait.unwrap_or_default().max(backoff);
                    // Bound the deadline to a representable instant even for a malformed header.
                    let deadline = Instant::now() + wait.min(Duration::from_secs(365 * 24 * 60 * 60));
                    session.retry_at = session.retry_at.max(Some(deadline));
                    if attempt >= MAX_RETRIES {
                        return Err(match (server_wait, session.retry_at) {
                            (Some(wait), Some(at)) if !wait.is_zero() => {
                                retry_after_error(at.saturating_duration_since(Instant::now()))
                            }
                            _ => ClientError::RateLimited,
                        });
                    }
                }
            }

            if retry {
                attempt += 1;
                continue;
            }

            // Read at most MAX_BODY bytes so a broken gateway can't exhaust phone memory.
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await.map_err(network_error)? {
                if bytes.len() + chunk.len() > MAX_BODY {
                    return Err(ClientError::Decode("response too large".into()));
                }
                bytes.extend_from_slice(&chunk);
            }
            let text = String::from_utf8_lossy(&bytes);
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
                // Only 401 means the session or credentials were rejected. A 403 also
                // comes from edge gateways (Cloudflare, WAF) while the cookie is still
                // good, so treating it as expiry would wipe a valid saved session.
                StatusCode::UNAUTHORIZED => ClientError::AuthFailure(message),
                _ => ClientError::Api { status: status.as_u16(), message },
            });
        }
    }

    fn build(&self, req: &Request, authorization: Option<&str>, cookies: &SessionCookies) -> Result<reqwest::RequestBuilder, ClientError> {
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
        if let Some(cookie) = cookies.header_value() {
            builder = builder.header(COOKIE, sensitive(&cookie)?);
        }
        Ok(builder)
    }
}

fn retry_after_error(wait: Duration) -> ClientError {
    ClientError::RetryAfter(wait.as_secs().saturating_add(u64::from(wait.subsec_nanos() != 0)))
}

/// `Retry-After` in seconds (the form VRChat uses); HTTP-date values are ignored.
fn retry_after(headers: &HeaderMap) -> Option<Duration> {
    let secs: u64 = headers.get(reqwest::header::RETRY_AFTER)?.to_str().ok()?.trim().parse().ok()?;
    Some(Duration::from_secs(secs))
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
