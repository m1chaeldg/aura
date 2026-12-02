use super::ResponsePaneView;
use crate::services::FormatService;
use crate::stores::ResponseBodyMode;
use aura_core::model::{AuraResponse, TestAssertion};
use gpui::{App, Hsla};

impl ResponsePaneView {
    pub fn format_body(body: &str, mode: ResponseBodyMode) -> String {
        let lang = FormatService::detect_language(body, None);
        FormatService::format_response_body(body, lang, mode)
    }

    pub fn assertion_counts(assertions: &[TestAssertion]) -> (usize, usize) {
        let total = assertions.len();
        let passed = assertions.iter().filter(|a| a.passed).count();
        (passed, total)
    }

    pub fn format_tests_text(resp: &AuraResponse) -> String {
        if resp.assertions.is_empty() {
            return "// No test assertions executed.".to_string();
        }
        let (passed, total) = Self::assertion_counts(&resp.assertions);
        let failed = total.saturating_sub(passed);
        let mut lines = vec![format!(
            "# Test Summary: {passed}/{total} passed, {failed} failed"
        )];
        for (idx, a) in resp.assertions.iter().enumerate() {
            let badge = if a.passed { "[PASS]" } else { "[FAIL]" };
            lines.push(format!(
                "{:>2}. {} {} ({} ms)",
                idx + 1,
                badge,
                a.name,
                a.duration_ms
            ));
            if !a.passed {
                if let Some(msg) = &a.message {
                    for mline in msg.lines() {
                        lines.push(format!("    Error: {mline}"));
                    }
                }
            }
        }
        lines.join("\n")
    }

    pub fn format_console_text(resp: &AuraResponse) -> String {
        if resp.console_logs.is_empty() {
            return "// No console output recorded.".to_string();
        }
        resp.console_logs
            .iter()
            .map(|log| {
                format!(
                    "[{}] [{:<5}] {}",
                    log.timestamp.format("%H:%M:%S%.3f"),
                    log.level.to_uppercase(),
                    log.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn status_color(status: u16, cx: &App) -> Hsla {
        crate::theme::status_color(status, cx)
    }

    pub fn format_size(bytes: usize) -> String {
        if bytes < 1024 {
            format!("{} B", bytes)
        } else if bytes < 1024 * 1024 {
            format!("{:.2} KB", bytes as f64 / 1024.0)
        } else {
            format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
        }
    }

    pub fn format_elapsed(elapsed_ms: u64) -> String {
        if elapsed_ms < 60_000 {
            format!("{:.1} s", elapsed_ms as f64 / 1000.0)
        } else {
            let mins = elapsed_ms / 60_000;
            let secs = (elapsed_ms % 60_000) as f64 / 1000.0;
            format!("{mins}m {secs:04.1}s")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ResponsePaneView;
    use aura_core::model::{AuraResponse, TestAssertion};

    #[test]
    fn format_elapsed_renders_seconds_and_minutes() {
        assert_eq!(ResponsePaneView::format_elapsed(0), "0.0 s");
        assert_eq!(ResponsePaneView::format_elapsed(350), "0.3 s");
        assert_eq!(ResponsePaneView::format_elapsed(1_240), "1.2 s");
        assert_eq!(ResponsePaneView::format_elapsed(65_400), "1m 05.4s");
    }

    #[test]
    fn format_size_formats_bytes_kb_and_mb() {
        assert_eq!(ResponsePaneView::format_size(512), "512 B");
        assert_eq!(ResponsePaneView::format_size(2048), "2.00 KB");
        assert_eq!(ResponsePaneView::format_size(2 * 1024 * 1024), "2.00 MB");
    }

    #[test]
    fn format_tests_text_handles_empty_and_mixed_assertions() {
        let mut resp = AuraResponse {
            status: 200,
            status_text: "OK".into(),
            duration_ms: 10,
            size_bytes: 0,
            headers: std::collections::HashMap::new(),
            body: String::new(),
            timestamp: chrono::Utc::now(),
            assertions: Vec::new(),
            console_logs: Vec::new(),
            script_errors: Vec::new(),
            sse_events: Vec::new(),
            stream_messages: Vec::new(),
            timing: None,
            captured_cookies: Vec::new(),
            next_request: None,
            stop_chain: false,
            exported_variables: std::collections::HashMap::new(),
        };
        assert_eq!(
            ResponsePaneView::format_tests_text(&resp),
            "// No test assertions executed."
        );
        resp.assertions = vec![
            TestAssertion {
                name: "status 200".into(),
                passed: true,
                message: None,
                duration_ms: 2,
            },
            TestAssertion {
                name: "body has id".into(),
                passed: false,
                message: Some("expected id\ngot null".into()),
                duration_ms: 5,
            },
        ];
        assert_eq!(ResponsePaneView::assertion_counts(&resp.assertions), (1, 2));
        let rendered = ResponsePaneView::format_tests_text(&resp);
        assert!(rendered.contains("1/2 passed, 1 failed"));
        assert!(rendered.contains("[PASS] status 200 (2 ms)"));
        assert!(rendered.contains("[FAIL] body has id (5 ms)"));
        assert!(rendered.contains("    Error: expected id"));
        assert!(rendered.contains("    Error: got null"));
    }
}
