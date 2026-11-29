//! VRChat I/O. Turns `vrc-protocol` requests into HTTP calls with the session cookies,
//! an honest User-Agent, 429 backoff and typed errors.

mod client;
pub mod cookies;
mod error;
pub mod secrets;

pub use client::{VrcClient, USER_AGENT};
pub use cookies::SessionCookies;
pub use error::ClientError;
pub use secrets::{AuthCookie, Password, PipelineToken, TwoFactorCookie};
