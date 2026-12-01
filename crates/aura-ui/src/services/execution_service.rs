//! Execution Service: Asynchronously coordinates HTTP execution and cancellation.

use anyhow::Result;
use aura_core::model::{AuraRequest, AuraResponse};
use aura_core::templating::TemplateContext;
use aura_engine::{execute_request_with_options, ExecutionOptions};
use parking_lot::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct ExecutionService {
    is_in_flight: Arc<AtomicBool>,
    token: Arc<RwLock<CancellationToken>>,
    started_at: Arc<RwLock<Option<std::time::Instant>>>,
    in_flight_tab_id: Arc<RwLock<Option<String>>>,
}

impl Default for ExecutionService {
    fn default() -> Self {
        Self {
            is_in_flight: Arc::new(AtomicBool::new(false)),
            token: Arc::new(RwLock::new(CancellationToken::new())),
            started_at: Arc::new(RwLock::new(None)),
            in_flight_tab_id: Arc::new(RwLock::new(None)),
        }
    }
}

impl ExecutionService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_in_flight(&self) -> bool {
        self.is_in_flight.load(Ordering::SeqCst)
    }

    pub fn cancellation_token(&self) -> CancellationToken {
        self.token.read().clone()
    }

    /// Marks execution as in-flight synchronously and returns a fresh cancellation token.
    /// Calling this before spawning ensures the UI immediately flips Send -> Cancel.
    pub fn begin_flight(&self) -> CancellationToken {
        self.begin_flight_internal(None)
    }

    /// Marks execution as in-flight for a specific tab and returns a fresh cancellation token.
    pub fn begin_flight_for_tab(&self, tab_id: impl Into<String>) -> CancellationToken {
        self.begin_flight_internal(Some(tab_id.into()))
    }

    fn begin_flight_internal(&self, tab_id: Option<String>) -> CancellationToken {
        let mut guard = self.token.write();
        *guard = CancellationToken::new();
        *self.started_at.write() = Some(std::time::Instant::now());
        *self.in_flight_tab_id.write() = tab_id;
        self.is_in_flight.store(true, Ordering::SeqCst);
        guard.clone()
    }

    /// Returns elapsed milliseconds for the current in-flight request, if any.
    pub fn elapsed_ms(&self) -> Option<u64> {
        if !self.is_in_flight() {
            return None;
        }
        self.started_at
            .read()
            .map(|t| t.elapsed().as_millis() as u64)
    }

    /// Returns elapsed milliseconds if a request is in-flight for `tab_id`.
    pub fn elapsed_ms_for_tab(&self, tab_id: &str) -> Option<u64> {
        if !self.is_in_flight() {
            return None;
        }
        let active_tab = self.in_flight_tab_id.read();
        if active_tab.as_deref() == Some(tab_id) {
            self.started_at
                .read()
                .map(|t| t.elapsed().as_millis() as u64)
        } else {
            None
        }
    }

    /// Execute request asynchronously off the main thread with cooperative cancellation.
    pub async fn dispatch(
        &self,
        request: AuraRequest,
        context: TemplateContext,
    ) -> Result<AuraResponse> {
        let cancel_token = self.begin_flight();
        self.dispatch_with_token(request, context, cancel_token)
            .await
    }

    /// Execute request using a pre-allocated cancellation token from `begin_flight()`.
    pub async fn dispatch_with_token(
        &self,
        request: AuraRequest,
        context: TemplateContext,
        cancel_token: CancellationToken,
    ) -> Result<AuraResponse> {
        let (_updated_req, resp) = self
            .dispatch_with_options(request, context, ExecutionOptions::default(), cancel_token)
            .await?;
        Ok(resp)
    }

    /// Execute request with mTLS/Vault options and return updated request (e.g., refreshed OAuth2 tokens).
    pub async fn dispatch_with_options(
        &self,
        mut request: AuraRequest,
        context: TemplateContext,
        options: ExecutionOptions,
        cancel_token: CancellationToken,
    ) -> Result<(AuraRequest, AuraResponse)> {
        tracing::info!(
            target: "aura_ui::execution",
            method = %request.method,
            url = %request.url,
            timeout_ms = request.settings.effective_timeout_ms(),
            has_pre_script = !request.scripts.pre_request.trim().is_empty(),
            has_post_script = !request.scripts.post_response.trim().is_empty(),
            has_tests = !request.scripts.tests.trim().is_empty(),
            "Dispatching async request in execution service"
        );
        self.is_in_flight.store(true, Ordering::SeqCst);
        {
            let mut started_guard = self.started_at.write();
            if started_guard.is_none() {
                *started_guard = Some(std::time::Instant::now());
            }
        }
        let started_at = std::time::Instant::now();

        tokio::select! {
            res = execute_request_with_options(&mut request, &context, &options) => {
                self.end_flight();
                match &res {
                    Ok(resp) => {
                        tracing::info!(
                            target: "aura_ui::execution",
                            method = %request.method,
                            url = %request.url,
                            status = resp.status,
                            status_text = %resp.status_text,
                            duration_ms = resp.duration_ms,
                            size_bytes = resp.size_bytes,
                            script_errors = resp.script_errors.len(),
                            "Execution service completed request"
                        );
                    }
                    Err(e) => {
                        tracing::error!(
                            target: "aura_ui::execution",
                            method = %request.method,
                            url = %request.url,
                            elapsed_ms = started_at.elapsed().as_millis() as u64,
                            error = %format!("{e:#}"),
                            "Request execution failed"
                        );
                    }
                }
                res.map(|resp| (request, resp))
            }
            _ = cancel_token.cancelled() => {
                self.end_flight();
                tracing::warn!(
                    target: "aura_ui::execution",
                    method = %request.method,
                    url = %request.url,
                    elapsed_ms = started_at.elapsed().as_millis() as u64,
                    stage = "in_flight_http_or_script",
                    "Request execution cancelled cooperatively"
                );
                Err(anyhow::anyhow!("Request execution cancelled"))
            }
        }
    }

    /// Marks execution as no longer in flight on normal completion.
    pub fn end_flight(&self) {
        self.is_in_flight.store(false, Ordering::SeqCst);
        *self.started_at.write() = None;
        *self.in_flight_tab_id.write() = None;
    }

    /// Cooperative abort via CancellationToken
    pub fn cancel(&self) {
        tracing::warn!(target: "aura_ui::execution", "Request cancellation requested");
        self.token.read().cancel();
        self.end_flight();
    }
}

#[cfg(test)]
mod tests {
    use super::ExecutionService;

    #[test]
    fn flight_elapsed_tracks_active_tab_and_clears_on_end_or_cancel() {
        let svc = ExecutionService::new();
        assert_eq!(svc.elapsed_ms(), None);
        assert_eq!(svc.elapsed_ms_for_tab("tab-1"), None);

        let _token = svc.begin_flight_for_tab("tab-1");
        assert!(svc.is_in_flight());
        assert!(svc.elapsed_ms().is_some());
        assert!(svc.elapsed_ms_for_tab("tab-1").is_some());
        assert_eq!(svc.elapsed_ms_for_tab("tab-2"), None);

        svc.end_flight();
        assert!(!svc.is_in_flight());
        assert_eq!(svc.elapsed_ms(), None);
        assert_eq!(svc.elapsed_ms_for_tab("tab-1"), None);

        let token = svc.begin_flight_for_tab("tab-2");
        assert!(svc.elapsed_ms_for_tab("tab-2").is_some());
        svc.cancel();
        assert!(token.is_cancelled());
        assert!(!svc.is_in_flight());
        assert_eq!(svc.elapsed_ms_for_tab("tab-2"), None);
    }
}
