mod save;
mod services;
mod streaming;

use super::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    /// Periodically refreshes the UI while a request is in flight so the response
    /// pane displays a live elapsed timer.
    pub(super) fn start_flight_timer(&self, cx: &mut Context<Self>) {
        let exec_svc = self.state.execution_service.clone();
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                while exec_svc.is_in_flight() {
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    if !exec_svc.is_in_flight() {
                        break;
                    }
                    if this.update(&mut cx, |_this, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    /// Dispatches active HTTP request via execution service off the main thread.
    pub fn dispatch_send_request(&mut self, cx: &mut Context<Self>) {
        if self.state.execution_service.is_in_flight() {
            tracing::warn!(
                target: "aura_ui::execution",
                "Send ignored because a request is already in flight"
            );
            return;
        }

        let active_tab = match self.state.tabs.get(self.state.active_tab_index) {
            Some(t) => t.clone(),
            None => return,
        };
        let execution_service = self.state.execution_service.clone();
        let tab_id = active_tab.id.clone();
        let raw_request_snapshot = active_tab.request.clone();
        let request = self
            .state
            .resolved_request_for_execution(&active_tab.request, active_tab.file_path.as_deref());
        let mut context = self.state.active_template_context();
        for (k, v) in &request.variables {
            context
                .request_vars
                .entry(k.clone())
                .or_insert_with(|| v.clone());
        }
        let history_resolved_url = context.render(&request.url);
        let history_env_name = self.state.active_environment_name();
        let history_ws_name = self.state.current_workspace_name();
        let started_at = std::time::Instant::now();
        let (mut runnable_entries, disk_paths, workspace_root, global_settings) =
            self.state.collect_runnable_seed_data();
        let mut options = aura_engine::ExecutionOptions {
            domain_certs: self.state.domain_client_certs.clone(),
            vault_config: self.state.vault_config.clone(),
            global_proxy: Some(self.state.global_proxy.clone()),
            cookie_jar: self.state.cookie_jar.clone(),
            interceptor: Some(self.state.interceptor_manager.clone()),
            ..Default::default()
        };

        if request.protocol == aura_core::model::RequestProtocol::Websocket {
            if self.state.is_active_ws_connected() {
                self.state.disconnect_ws_tab(&tab_id);
                self.state.status_message = Some("WebSocket disconnected".to_string());
                cx.notify();
            } else {
                self.dispatch_connect_websocket(cx);
            }
            return;
        }

        if request.protocol == aura_core::model::RequestProtocol::Sse {
            self.dispatch_sse_stream(tab_id, request, context, cx);
            return;
        }

        if request.protocol == aura_core::model::RequestProtocol::Grpc {
            self.dispatch_grpc_request(tab_id, request, context, cx);
            return;
        }

        let cancel_token = execution_service.begin_flight_for_tab(tab_id.clone());
        self.start_flight_timer(cx);

        tracing::info!(
            target: "aura_ui::execution",
            tab_id = %tab_id,
            method = %request.method,
            url = %request.url,
            "UI dispatched request; Send button switched to Cancel"
        );
        self.state.status_message = Some(format!("Sending {} {}...", request.method, request.url));
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                if !disk_paths.is_empty() {
                    let loaded_disk = cx
                        .background_executor()
                        .spawn(async move {
                            let mut loaded = Vec::new();
                            for (path, rel_path) in disk_paths {
                                if let Ok(content) = std::fs::read_to_string(&path) {
                                    if let Ok(raw_req) = aura_sync::toml_to_request(&content, None)
                                        .or_else(|_| aura_parser::parse_request(&content))
                                    {
                                        let resolved = if let Some(ref root) = workspace_root {
                                            aura_engine::runner::resolve_request_with_disk_scopes(
                                                root,
                                                &path,
                                                &raw_req,
                                                &global_settings,
                                            )
                                        } else {
                                            aura_core::model::AuraRequest::resolve_with_ancestors(
                                                &raw_req,
                                                &[],
                                                &global_settings,
                                            )
                                            .0
                                        };
                                        loaded.push(aura_engine::RunnableRequestEntry {
                                            id: resolved.id.clone(),
                                            name: resolved.name.clone(),
                                            path: rel_path,
                                            request: resolved,
                                        });
                                    }
                                }
                            }
                            loaded
                        })
                        .await;
                    runnable_entries.extend(loaded_disk);
                }
                options.runnable_requests = runnable_entries;

                let result = execution_service
                    .dispatch_with_options(request, context, options, cancel_token)
                    .await;
                let _ = this.update(&mut cx, |this, cx| {
                    match result {
                        Ok((updated_req, resp)) => {
                            let test_summary = if resp.assertions.is_empty() {
                                String::new()
                            } else {
                                let passed = resp.assertions.iter().filter(|a| a.passed).count();
                                format!(" • {passed}/{} Tests Passed", resp.assertions.len())
                            };
                            this.state.status_message =
                                if let Some(first_err) = resp.script_errors.first() {
                                    Some(format!(
                                        "⚠ {} error: {}",
                                        first_err.stage, first_err.message
                                    ))
                                } else {
                                    Some(format!(
                                        "Response: {} {} ({} ms, {}){}",
                                        resp.status,
                                        resp.status_text,
                                        resp.duration_ms,
                                        resp.formatted_size(),
                                        test_summary
                                    ))
                                };
                            if !resp.captured_cookies.is_empty() {
                                this.state
                                    .ingest_captured_cookies(resp.captured_cookies.clone());
                            }
                            if let Some(tab) = this.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                                if updated_req.auth != tab.request.auth {
                                    tab.request.auth = updated_req.auth;
                                    tab.mark_dirty(true);
                                }
                                tab.response = Some(resp.clone());
                            }
                            let entry = aura_core::model::HistoryEntry::from_execution(
                                raw_request_snapshot,
                                history_resolved_url,
                                history_env_name,
                                history_ws_name,
                                resp,
                            );
                            this.state.history_store.record(entry);
                            this.spawn_save_history(cx);
                        }
                        Err(e) => {
                            tracing::warn!(
                                target: "aura_ui::execution",
                                tab_id = %tab_id,
                                error = %e,
                                "Request did not complete"
                            );
                            this.state.status_message = Some(format!("Request failed: {e}"));
                            let entry = aura_core::model::HistoryEntry::from_error(
                                raw_request_snapshot,
                                history_resolved_url,
                                history_env_name,
                                history_ws_name,
                                e.to_string(),
                                started_at.elapsed().as_millis() as u64,
                            );
                            this.state.history_store.record(entry);
                            this.spawn_save_history(cx);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
