//! Request/Response History domain model.

use super::{AuraRequest, AuraResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Maximum response body size (in bytes) persisted per history entry (1 MiB).
pub const MAX_HISTORY_BODY_BYTES: usize = 1024 * 1024;

/// A single recorded API request/response execution in history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    /// Raw request preserving `{{variables}}` so secrets are not expanded on disk
    /// and re-sending respects the active environment.
    pub request: AuraRequest,
    /// Rendered/resolved URL at the time of execution for display and search.
    #[serde(default)]
    pub resolved_url: String,
    #[serde(default)]
    pub environment_name: Option<String>,
    #[serde(default)]
    pub workspace_name: Option<String>,
    #[serde(default)]
    pub response: Option<AuraResponse>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub body_truncated: bool,
    #[serde(default)]
    pub is_favorite: bool,
}

impl HistoryEntry {
    /// Creates a history entry from a completed request/response execution.
    pub fn from_execution(
        request: AuraRequest,
        resolved_url: String,
        environment_name: Option<String>,
        workspace_name: Option<String>,
        response: AuraResponse,
    ) -> Self {
        let duration_ms = response.duration_ms;
        let (truncated_resp, body_truncated) = truncate_response_body(response);
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            request,
            resolved_url,
            environment_name,
            workspace_name,
            response: Some(truncated_resp),
            error: None,
            duration_ms,
            body_truncated,
            is_favorite: false,
        }
    }

    /// Creates a history entry from a failed or timed-out request execution.
    pub fn from_error(
        request: AuraRequest,
        resolved_url: String,
        environment_name: Option<String>,
        workspace_name: Option<String>,
        error: String,
        duration_ms: u64,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            request,
            resolved_url,
            environment_name,
            workspace_name,
            response: None,
            error: Some(error),
            duration_ms,
            body_truncated: false,
            is_favorite: false,
        }
    }

    /// Returns the HTTP status code if a response was received.
    pub fn status_code(&self) -> Option<u16> {
        self.response.as_ref().map(|r| r.status)
    }

    /// Returns the display URL (resolved URL if non-empty, otherwise raw request URL).
    pub fn display_url(&self) -> &str {
        if !self.resolved_url.trim().is_empty() {
            &self.resolved_url
        } else {
            &self.request.url
        }
    }
}

/// Truncates `resp.body` at a valid UTF-8 boundary if it exceeds `MAX_HISTORY_BODY_BYTES`.
pub fn truncate_response_body(mut resp: AuraResponse) -> (AuraResponse, bool) {
    if resp.body.len() <= MAX_HISTORY_BODY_BYTES {
        return (resp, false);
    }
    let mut end = MAX_HISTORY_BODY_BYTES;
    while end > 0 && !resp.body.is_char_boundary(end) {
        end -= 1;
    }
    resp.body.truncate(end);
    (resp, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::HttpMethod;
    use std::collections::HashMap;

    fn dummy_response(status: u16, duration_ms: u64, body: String) -> AuraResponse {
        AuraResponse {
            status,
            status_text: "OK".to_string(),
            duration_ms,
            size_bytes: body.len(),
            headers: HashMap::new(),
            body,
            timestamp: Utc::now(),
            assertions: Vec::new(),
            console_logs: Vec::new(),
            script_errors: Vec::new(),
            sse_events: Vec::new(),
            stream_messages: Vec::new(),
            timing: None,
            captured_cookies: Vec::new(),
            next_request: None,
            stop_chain: false,
            exported_variables: HashMap::new(),
        }
    }

    #[test]
    fn from_execution_preserves_raw_request_and_truncates_large_body() {
        let req = AuraRequest::new("Get Users", HttpMethod::GET, "{{base_url}}/users");
        let resp = dummy_response(200, 42, "a".repeat(MAX_HISTORY_BODY_BYTES + 500));

        let entry = HistoryEntry::from_execution(
            req.clone(),
            "https://api.example.com/users".to_string(),
            Some("Production".to_string()),
            Some("Demo".to_string()),
            resp,
        );

        assert_eq!(entry.request.url, "{{base_url}}/users");
        assert_eq!(entry.resolved_url, "https://api.example.com/users");
        assert_eq!(entry.status_code(), Some(200));
        assert_eq!(entry.duration_ms, 42);
        assert!(entry.body_truncated);
        assert_eq!(
            entry.response.as_ref().unwrap().body.len(),
            MAX_HISTORY_BODY_BYTES
        );
        assert!(!entry.is_favorite);
    }

    #[test]
    fn truncate_respects_utf8_boundaries() {
        // 4-byte emoji repeated past limit
        let count = (MAX_HISTORY_BODY_BYTES / 4) + 10;
        let resp = dummy_response(200, 10, "🚀".repeat(count));
        let (truncated, was_truncated) = truncate_response_body(resp);
        assert!(was_truncated);
        assert!(truncated.body.len() <= MAX_HISTORY_BODY_BYTES);
        assert!(std::str::from_utf8(truncated.body.as_bytes()).is_ok());
    }

    #[test]
    fn from_error_records_failure_without_response() {
        let req = AuraRequest::new("Broken", HttpMethod::POST, "https://bad.local");
        let entry = HistoryEntry::from_error(
            req,
            "https://bad.local".to_string(),
            None,
            None,
            "connection refused".to_string(),
            15,
        );
        assert!(entry.response.is_none());
        assert_eq!(entry.error.as_deref(), Some("connection refused"));
        assert_eq!(entry.status_code(), None);
    }
}
