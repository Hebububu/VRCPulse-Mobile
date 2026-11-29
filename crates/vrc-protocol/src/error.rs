use serde_json::Value;

/// Pulls the human-readable message out of a VRChat error body.
///
/// VRChat answers errors as `{"error": {"message": "...", "status_code": 401}}`; a few
/// endpoints use a bare `{"message": "..."}`. Messages sometimes arrive wrapped in
/// literal quotes (`"\"Invalid Username/Email or Password\""`), which are stripped.
pub fn error_message(body: &Value) -> Option<String> {
    let msg = body
        .get("error")
        .and_then(|e| e.get("message").or(Some(e)))
        .and_then(Value::as_str)
        .or_else(|| body.get("message").and_then(Value::as_str))?;
    let trimmed = msg.trim().trim_matches('"').trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_nested_error_message_and_strips_quotes() {
        let body = json!({ "error": { "message": "\"Invalid Username/Email or Password\"", "status_code": 401 } });
        assert_eq!(error_message(&body).as_deref(), Some("Invalid Username/Email or Password"));
    }

    #[test]
    fn reads_flat_message_and_string_error() {
        assert_eq!(error_message(&json!({ "message": "nope" })).as_deref(), Some("nope"));
        assert_eq!(error_message(&json!({ "error": "bad" })).as_deref(), Some("bad"));
        assert_eq!(error_message(&json!({ "ok": true })), None);
    }
}
