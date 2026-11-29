//! Authentication calls (design doc §2).
//!
//! Login flow: `GET auth/user` with a Basic header. VRChat answers either the current
//! user, or `{"requiresTwoFactorAuth": [...]}` plus a partial `auth` cookie. The client
//! then posts the code to `auth/twofactorauth/{method}/verify`, which sets the
//! `twoFactorAuth` cookie, and fetches `auth/user` again.

use base64::Engine as _;
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde_json::{json, Value};

use crate::request::Request;
use crate::user::CurrentUser;

/// Second-factor methods VRChat can ask for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TwoFactorMethod {
    /// Authenticator app code (`"totp"`).
    Totp,
    /// One-time recovery code (`"otp"`).
    Otp,
    /// Code sent by email (`"emailOtp"`).
    EmailOtp,
    /// A method this build can't verify (for example `"passkey"`).
    Other(String),
}

impl TwoFactorMethod {
    pub fn from_wire(s: &str) -> Self {
        match s {
            "totp" => Self::Totp,
            "otp" => Self::Otp,
            "emailOtp" => Self::EmailOtp,
            other => Self::Other(other.to_string()),
        }
    }

    pub fn as_wire(&self) -> &str {
        match self {
            Self::Totp => "totp",
            Self::Otp => "otp",
            Self::EmailOtp => "emailOtp",
            Self::Other(s) => s,
        }
    }

    /// Whether this build can verify the method.
    pub fn is_supported(&self) -> bool {
        !matches!(self, Self::Other(_))
    }

    /// Path segment of the verify endpoint, or `None` when unsupported.
    fn verify_segment(&self) -> Option<&'static str> {
        match self {
            Self::Totp => Some("totp"),
            Self::Otp => Some("otp"),
            Self::EmailOtp => Some("emailotp"),
            Self::Other(_) => None,
        }
    }

    /// Display preference: authenticator first, then email, then recovery code.
    fn rank(&self) -> u8 {
        match self {
            Self::Totp => 0,
            Self::EmailOtp => 1,
            Self::Otp => 2,
            Self::Other(_) => 3,
        }
    }
}

/// What `GET auth/user` meant.
#[derive(Debug, Clone, PartialEq)]
pub enum LoginReply {
    Authenticated(Box<CurrentUser>),
    /// A second factor is needed. Methods are ordered by preference; unsupported ones
    /// are kept so the caller can explain why it can't continue.
    TwoFactorRequired(Vec<TwoFactorMethod>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The body was neither a user nor a 2FA challenge.
    Unexpected(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unexpected(why) => write!(f, "unexpected response: {why}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Characters VRChat expects percent-encoded in Basic credentials. Matches JavaScript's
/// `encodeURIComponent`, which is what the official site uses.
const URI_COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// Value for the `Authorization` header on the login call:
/// `Basic base64(encodeURIComponent(username) + ":" + encodeURIComponent(password))`.
pub fn basic_auth_header(username: &str, password: &str) -> String {
    let user = utf8_percent_encode(username.trim(), URI_COMPONENT);
    let pass = utf8_percent_encode(password, URI_COMPONENT);
    let raw = format!("{user}:{pass}");
    format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(raw))
}

/// `GET auth/user`: login (with a Basic header) or fetch the current user (with cookies).
pub fn current_user() -> Request {
    Request::get("auth/user")
}

/// `POST auth/twofactorauth/{totp|otp|emailotp}/verify`. `None` for unsupported methods.
pub fn verify_two_factor(method: &TwoFactorMethod, code: &str) -> Option<Request> {
    let segment = method.verify_segment()?;
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    Some(Request::post(format!("auth/twofactorauth/{segment}/verify"), json!({ "code": code })))
}

/// `GET auth`: session probe; returns `{ok, token}` where `token` is the pipeline token.
pub fn auth_token() -> Request {
    Request::get("auth")
}

/// `PUT logout`: invalidates the `auth` cookie server side.
pub fn logout() -> Request {
    Request::put("logout")
}

/// Interprets a successful (2xx) `GET auth/user` body.
pub fn parse_login_reply(body: Value) -> Result<LoginReply, ParseError> {
    if let Some(methods) = body.get("requiresTwoFactorAuth") {
        let mut methods: Vec<TwoFactorMethod> = methods
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).map(TwoFactorMethod::from_wire).collect())
            .unwrap_or_default();
        methods.sort_by_key(TwoFactorMethod::rank);
        methods.dedup();
        return Ok(LoginReply::TwoFactorRequired(methods));
    }
    parse_current_user(body).map(|u| LoginReply::Authenticated(Box::new(u)))
}

/// Parses a current-user body; requires a non-empty `id`.
pub fn parse_current_user(body: Value) -> Result<CurrentUser, ParseError> {
    let user: CurrentUser =
        serde_json::from_value(body).map_err(|e| ParseError::Unexpected(format!("current user: {e}")))?;
    if user.id.is_empty() {
        return Err(ParseError::Unexpected("current user without id".into()));
    }
    Ok(user)
}

/// Interprets a 2xx verify body: `{"verified": true}`.
pub fn parse_verify_reply(body: &Value) -> bool {
    body.get("verified").and_then(Value::as_bool).unwrap_or(false)
}

/// Extracts the pipeline token from a `GET auth` body; `None` unless `ok` is true.
pub fn parse_auth_token(body: &Value) -> Option<String> {
    let ok = body.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let token = body.get("token").and_then(Value::as_str)?;
    (ok && !token.is_empty()).then(|| token.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::Method;

    #[test]
    fn basic_header_percent_encodes_before_base64() {
        // "a b@x.com:p:ss" after encodeURIComponent → "a%20b%40x.com:p%3Ass"
        let header = basic_auth_header(" a b@x.com ", "p:ss");
        let encoded = header.strip_prefix("Basic ").unwrap();
        let decoded = base64::engine::general_purpose::STANDARD.decode(encoded).unwrap();
        assert_eq!(String::from_utf8(decoded).unwrap(), "a%20b%40x.com:p%3Ass");
    }

    #[test]
    fn two_factor_challenge_orders_methods_and_keeps_unknown() {
        let reply = parse_login_reply(json!({ "requiresTwoFactorAuth": ["otp", "passkey", "emailOtp", "totp"] })).unwrap();
        assert_eq!(
            reply,
            LoginReply::TwoFactorRequired(vec![
                TwoFactorMethod::Totp,
                TwoFactorMethod::EmailOtp,
                TwoFactorMethod::Otp,
                TwoFactorMethod::Other("passkey".into()),
            ])
        );
    }

    #[test]
    fn login_reply_with_user_is_authenticated() {
        let reply = parse_login_reply(json!({ "id": "usr_1", "displayName": "Ari" })).unwrap();
        assert!(matches!(reply, LoginReply::Authenticated(u) if u.id == "usr_1"));
    }

    #[test]
    fn user_without_id_is_rejected() {
        assert!(parse_login_reply(json!({ "displayName": "Ari" })).is_err());
    }

    #[test]
    fn verify_request_paths_and_code_cleanup() {
        let req = verify_two_factor(&TwoFactorMethod::EmailOtp, "123 456").unwrap();
        assert_eq!(req.method, Method::Post);
        assert_eq!(req.path, "auth/twofactorauth/emailotp/verify");
        assert_eq!(req.body, Some(json!({ "code": "123456" })));
        assert_eq!(verify_two_factor(&TwoFactorMethod::Totp, "1").unwrap().path, "auth/twofactorauth/totp/verify");
        assert_eq!(verify_two_factor(&TwoFactorMethod::Otp, "1").unwrap().path, "auth/twofactorauth/otp/verify");
        assert!(verify_two_factor(&TwoFactorMethod::Other("passkey".into()), "1").is_none());
    }

    #[test]
    fn verify_and_token_parsing() {
        assert!(parse_verify_reply(&json!({ "verified": true })));
        assert!(!parse_verify_reply(&json!({ "verified": false })));
        assert_eq!(parse_auth_token(&json!({ "ok": true, "token": "t" })).as_deref(), Some("t"));
        assert_eq!(parse_auth_token(&json!({ "ok": false, "token": "t" })), None);
    }
}
