use crate::app_state::LoadModalTab;
use crate::views::workspace_view::AuraWorkspaceView;
use aura_engine::runner::run_collection_with_cancel;
use aura_sync::LoadTargetScope;
use gpui::*;
use tokio_util::sync::CancellationToken;

impl AuraWorkspaceView {
    pub(in crate::views::workspace_view) fn spawn_start_load_test(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.state.load_is_running {
            return;
        }

        let requests = self.state.effective_load_requests();
        if requests.is_empty() {
            self.state.load_error = Some(match &self.state.load_target_scope {
                LoadTargetScope::ActiveRequest => {
                    "No active request tab open to benchmark.".to_string()
                }
                LoadTargetScope::Workspace => {
                    "No included requests found in the active workspace.".to_string()
                }
                LoadTargetScope::Folder { relative_path } => {
                    format!("No included requests found in folder '{relative_path}'.")
                }
            });
            cx.notify();
            return;
        }

        let config = self.state.build_load_runner_config();
        let context = self.state.template_context_for_load();
        let options = aura_engine::ExecutionOptions {
            domain_certs: self.state.domain_client_certs.clone(),
            vault_config: self.state.vault_config.clone(),
            global_proxy: Some(self.state.global_proxy.clone()),
            cookie_jar: self.state.cookie_jar.clone(),
            interceptor: Some(self.state.interceptor_manager.clone()),
            ..Default::default()
        };

        let cancel = CancellationToken::new();
        self.state.load_cancel = Some(cancel.clone());
        self.state.load_is_running = true;
        self.state.load_error = None;
        self.state.load_report = None;
        self.state.load_live_records.clear();
        self.state.load_modal_tab = LoadModalTab::ResultsAndCharts;
        self.state.status_message = Some(format!(
            "Load test started ({} profile, {} request template(s))...",
            self.state.load_profile_mode.label(),
            requests.len()
        ));
        cx.notify();

        let (log_tx, mut log_rx) =
            tokio::sync::mpsc::unbounded_channel::<aura_engine::RunnerExecutionRecord>();

        // Stream live records incrementally into UI state
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                while let Some(rec) = log_rx.recv().await {
                    let updated = this.update(&mut cx, |this, cx| {
                        this.state.load_live_records.push(rec);
                        if this.state.load_live_records.len() > 2000 {
                            let excess = this.state.load_live_records.len() - 2000;
                            this.state.load_live_records.drain(0..excess);
                        }
                        cx.notify();
                    });
                    if updated.is_err() {
                        break;
                    }
                }
            }
        })
        .detach();

        // Execute multi-VU runner on dedicated Tokio runtime off the GPUI thread
        let bg_task = cx.background_executor().spawn(async move {
            run_on_tokio_runtime(requests, context, options, config, Some(log_tx), cancel).await
        });

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = bg_task.await;
                let _ = this.update(&mut cx, |this, cx| {
                    this.state.load_is_running = false;
                    this.state.load_cancel = None;
                    match res {
                        Ok(report) => {
                            this.state.status_message = Some(format!(
                                "Load test complete: {} reqs, {:.1} RPS, p95 {} ms ({:.1}% err)",
                                report.total_requests,
                                report.requests_per_second,
                                report.p95_latency_ms,
                                report.error_rate_percent
                            ));
                            this.state.load_report = Some(report);
                        }
                        Err(e) => {
                            let msg = format!("{e:#}");
                            this.state.load_error = Some(msg.clone());
                            this.state.status_message = Some(format!("Load test failed: {msg}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(in crate::views::workspace_view) fn stop_load_test(&mut self, cx: &mut Context<Self>) {
        if let Some(cancel) = self.state.load_cancel.take() {
            cancel.cancel();
            self.state.status_message = Some("Stopping load test gracefully...".to_string());
            cx.notify();
        }
    }
}

async fn run_on_tokio_runtime(
    requests: Vec<aura_core::model::AuraRequest>,
    context: aura_core::templating::TemplateContext,
    options: aura_engine::ExecutionOptions,
    config: aura_engine::RunnerConfig,
    log_tx: Option<tokio::sync::mpsc::UnboundedSender<aura_engine::RunnerExecutionRecord>>,
    cancel: CancellationToken,
) -> anyhow::Result<aura_engine::RunnerReport> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Ok(
            run_collection_with_cancel(requests, context, options, config, log_tx, cancel).await,
        );
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()?;
    Ok(rt.block_on(run_collection_with_cancel(
        requests, context, options, config, log_tx, cancel,
    )))
}
