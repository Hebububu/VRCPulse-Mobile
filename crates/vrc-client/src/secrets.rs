//! Bearer credentials as newtypes whose `Debug`/`Display` print `***` (design doc R2).
//! Read the real value only through `expose()`, at the one place it goes on the wire.

use std::fmt;

macro_rules! secret {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, PartialEq, Eq)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            /// The raw value. Never log it.
            pub fn expose(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!(stringify!($name), "(***)"))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("***")
            }
        }
    };
}

secret!(
    /// The `auth` session cookie.
    AuthCookie
);
secret!(
    /// The `twoFactorAuth` cookie that remembers a verified device.
    TwoFactorCookie
);
secret!(
    /// The WebSocket pipeline token from `GET auth`.
    PipelineToken
);
secret!(
    /// A password typed at login. Held only for the duration of the call.
    Password
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_never_shows_the_value() {
        let values = [
            format!("{:?}", AuthCookie::new("authcookie_abc")),
            format!("{}", AuthCookie::new("authcookie_abc")),
            format!("{:?}", TwoFactorCookie::new("tfa_abc")),
            format!("{:?}", PipelineToken::new("authcookie_abc")),
            format!("{:?}", Password::new("hunter2")),
            format!("{:?}", Some(AuthCookie::new("authcookie_abc"))),
        ];
        for v in values {
            assert!(!v.contains("abc") && !v.contains("hunter2"), "leaked: {v}");
        }
    }
}
