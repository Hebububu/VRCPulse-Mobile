/// Typed transport errors so callers can tell "log in again" from "try again"
/// (design doc §1).
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ClientError {
    /// 401: the credentials or session were rejected.
    #[error("not authorized: {0}")]
    AuthFailure(String),
    /// 429 after the retry budget was spent.
    #[error("rate limited by VRChat")]
    RateLimited,
    #[error("rate limited by VRChat; retry after {0} seconds")]
    RetryAfter(u64),
    #[error("the VRChat session changed while the request was in flight")]
    SessionChanged,
    /// No response (offline, DNS, TLS, timeout).
    #[error("network error: {0}")]
    Network(String),
    /// Any other non-2xx answer, with VRChat's message when it gave one.
    #[error("VRChat error {status}: {message}")]
    Api { status: u16, message: String },
    /// A 2xx body we couldn't interpret.
    #[error("unexpected response: {0}")]
    Decode(String),
}
