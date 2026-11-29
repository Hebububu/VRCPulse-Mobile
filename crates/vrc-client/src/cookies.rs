//! The two cookies VRChat sessions need (`auth`, `twoFactorAuth`), kept by hand rather
//! than in a general cookie jar: we send them only to the API host, persist only these
//! two (design doc premise 6), and can tell exactly when the server clears one.

use std::fmt;

use crate::secrets::{AuthCookie, TwoFactorCookie};

#[derive(Clone, Default, PartialEq, Eq)]
pub struct SessionCookies {
    pub auth: Option<AuthCookie>,
    pub two_factor: Option<TwoFactorCookie>,
}

impl fmt::Debug for SessionCookies {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionCookies")
            .field("auth", &self.auth.is_some())
            .field("two_factor", &self.two_factor.is_some())
            .finish()
    }
}

impl SessionCookies {
    pub fn is_empty(&self) -> bool {
        self.auth.is_none() && self.two_factor.is_none()
    }

    /// `Cookie` request header value, or `None` when there is nothing to send.
    pub fn header_value(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(a) = &self.auth {
            parts.push(format!("auth={}", a.expose()));
        }
        if let Some(t) = &self.two_factor {
            parts.push(format!("twoFactorAuth={}", t.expose()));
        }
        (!parts.is_empty()).then(|| parts.join("; "))
    }

    /// Applies one `Set-Cookie` header. Other cookie names are ignored. An empty value,
    /// `Max-Age=0` or a past `Expires` clears the cookie.
    pub fn absorb_set_cookie(&mut self, header: &str) {
        let mut attrs = header.split(';').map(str::trim);
        let Some((name, value)) = attrs.next().and_then(|nv| nv.split_once('=')) else {
            return;
        };
        let value = value.trim().trim_matches('"');
        let cleared = value.is_empty()
            || attrs.any(|a| {
                let lower = a.to_ascii_lowercase();
                lower == "max-age=0" || lower.starts_with("max-age=-") || lower.contains("1970")
            });
        match name.trim() {
            "auth" => self.auth = (!cleared).then(|| AuthCookie::new(value)),
            "twoFactorAuth" => self.two_factor = (!cleared).then(|| TwoFactorCookie::new(value)),
            _ => {}
        }
    }

    /// Serializes for the secure store as `auth=...\ntwoFactorAuth=...`.
    pub fn to_store_string(&self) -> String {
        let mut out = String::new();
        if let Some(a) = &self.auth {
            out.push_str("auth=");
            out.push_str(a.expose());
            out.push('\n');
        }
        if let Some(t) = &self.two_factor {
            out.push_str("twoFactorAuth=");
            out.push_str(t.expose());
            out.push('\n');
        }
        out
    }

    /// Inverse of [`Self::to_store_string`]. Unknown lines are ignored.
    pub fn from_store_string(s: &str) -> Self {
        let mut cookies = Self::default();
        for line in s.lines() {
            match line.split_once('=') {
                Some(("auth", v)) if !v.is_empty() => cookies.auth = Some(AuthCookie::new(v)),
                Some(("twoFactorAuth", v)) if !v.is_empty() => cookies.two_factor = Some(TwoFactorCookie::new(v)),
                _ => {}
            }
        }
        cookies
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absorbs_and_clears() {
        let mut c = SessionCookies::default();
        c.absorb_set_cookie("auth=authcookie_1; Path=/; HttpOnly; Max-Age=31536000");
        c.absorb_set_cookie("twoFactorAuth=tfa_1; Path=/; Secure");
        c.absorb_set_cookie("other=x; Path=/");
        assert_eq!(c.header_value().as_deref(), Some("auth=authcookie_1; twoFactorAuth=tfa_1"));

        c.absorb_set_cookie("auth=; Path=/; Max-Age=0");
        assert!(c.auth.is_none());
        c.absorb_set_cookie("twoFactorAuth=gone; Expires=Thu, 01 Jan 1970 00:00:00 GMT");
        assert!(c.two_factor.is_none());
        assert!(c.is_empty());
    }

    #[test]
    fn store_round_trip_and_debug_is_redacted() {
        let mut c = SessionCookies::default();
        c.absorb_set_cookie("auth=authcookie_abc");
        c.absorb_set_cookie("twoFactorAuth=tfa_abc");
        assert_eq!(SessionCookies::from_store_string(&c.to_store_string()), c);
        assert!(!format!("{c:?}").contains("abc"));
    }
}
