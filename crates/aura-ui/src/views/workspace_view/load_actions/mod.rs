//! Async Load Testing & Collection Runner controller with live streaming metrics
//! and workspace integration (ordered discovery, dirty-tab overrides, saved profiles).

mod runner;
mod workspace;

use super::AuraWorkspaceView;
use aura_sync::to_workspace_relative_string;
use gpui::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadExportFormat {
    CsvJtl,
    Json,
    Html,
}

impl AuraWorkspaceView {
    pub(super) fn spawn_pick_load_data_file(&mut self, cx: &mut Context<Self>) {
        self.spawn_modal_file_dialog(
            crate::services::WorkspaceService::data_file_dialog(),
            cx,
            |d| async move { d.pick_file().await.map(|h| h.path().to_path_buf()) },
            |this, path, _cx| {
                let Some(path) = path else {
                    return;
                };
                let stored = match &this.state.workspace_store.workspace_root {
                    Some(root) if path.starts_with(root) => to_workspace_relative_string(root, &path),
                    _ => path.display().to_string(),
                };
                this.state.load_data_file_path = stored;
                this.state.load_data_enabled = true;
            },
        );
    }

    pub(super) fn spawn_export_load_report(
        &mut self,
        fmt: LoadExportFormat,
        cx: &mut Context<Self>,
    ) {
        let report_opt = self.state.load_report.clone();
        let records = report_opt
            .as_ref()
            .map(|r| r.execution_log.clone())
            .unwrap_or_else(|| self.state.load_live_records.clone());
        if records.is_empty() && report_opt.is_none() {
            self.state.status_message = Some("Run a load test before exporting a report.".into());
            cx.notify();
            return;
        }

        let report = report_opt.unwrap_or_else(|| {
            let total_dur = records.iter().map(|r| r.elapsed_ms).max().unwrap_or(1);
            aura_engine::RunnerReport {
                total_requests: records.len(),
                total_duration_ms: total_dur,
                execution_log: records.clone(),
                ..Default::default()
            }
        });

        let (default_name, ext) = match fmt {
            LoadExportFormat::CsvJtl => ("aura-load-samples.csv", "csv"),
            LoadExportFormat::Json => ("aura-load-report.json", "json"),
            LoadExportFormat::Html => ("aura-load-report.html", "html"),
        };

        self.spawn_modal_file_dialog(
            crate::services::WorkspaceService::save_report_file_dialog(default_name, ext),
            cx,
            |d| async move { d.save_file().await.map(|h| h.path().to_path_buf()) },
            move |_this, path, cx| {
                let Some(path) = path else {
                    return;
                };
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        let content_res: anyhow::Result<String> = match fmt {
                            LoadExportFormat::CsvJtl => {
                                Ok(aura_engine::export_samples_jtl_csv(&report.execution_log))
                            }
                            LoadExportFormat::Json => aura_engine::export_samples_json(&report),
                            LoadExportFormat::Html => Ok(aura_engine::generate_html_report(
                                "Aura Load Test Report",
                                &report,
                            )),
                        };
                        let write_res = match content_res {
                            Ok(body) => tokio::fs::write(&path, body)
                                .await
                                .map_err(anyhow::Error::from),
                            Err(e) => Err(e),
                        };
                        let _ = this.update(&mut cx, |this, cx| {
                            this.state.status_message = Some(match write_res {
                                Ok(()) => format!("Exported report to {}", path.display()),
                                Err(e) => format!("Failed to export report: {e:#}"),
                            });
                            cx.notify();
                        });
                    }
                })
                .detach();
            },
        );
    }
}
