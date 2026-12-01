use super::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    /// Periodically refreshes the UI while a request is in flight so the response
    /// pane displays a live elapsed timer.
    fn start_flight_timer(&self, cx: &mut Context<Self>) {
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
        let options = aura_engine::ExecutionOptions {
            domain_certs: self.state.domain_client_certs.clone(),
            vault_config: self.state.vault_config.clone(),
            global_proxy: Some(self.state.global_proxy.clone()),
            cookie_jar: self.state.cookie_jar.clone(),
            interceptor: Some(self.state.interceptor_manager.clone()),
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
                                format!(" â€¢ {passed}/{} Tests Passed", resp.assertions.len())
                            };
                            this.state.status_message =
                                if let Some(first_err) = resp.script_errors.first() {
                                    Some(format!(
                                        "âš  {} error: {}",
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
                                tab.response = Some(resp);
                            }
                        }
                        Err(e) => {
                            tracing::warn!(
                                target: "aura_ui::execution",
                                tab_id = %tab_id,
                                error = %e,
                                "Request did not complete"
                            );
                            this.state.status_message = Some(format!("Request failed: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn dispatch_connect_websocket(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.state.active_tab().cloned() else {
            return;
        };
        let tab_id = tab.id.clone();
        let request = self
            .state
            .resolved_request_for_execution(&tab.request, tab.file_path.as_deref());
        let mut ctx = self.state.active_template_context();
        for (k, v) in &request.variables {
            ctx.request_vars
                .entry(k.clone())
                .or_insert_with(|| v.clone());
        }
        let url = ctx.render(&request.url);
        let mut headers: Vec<(String, String)> = request
            .headers
            .iter()
            .filter(|h| h.enabled)
            .map(|h| (ctx.render(&h.key), ctx.render(&h.value)))
            .collect();
        let mut dummy_params = Vec::new();
        let rendered_auth = render_auth_tokens(&request.auth, &ctx);
        aura_core::security::apply_auth(&rendered_auth, &mut headers, &mut dummy_params);
        let verify_ssl = request.settings.effective_verify_ssl();

        self.state.status_message = Some(format!("Connecting WebSocket {url}..."));
        self.state.active_response_tab = crate::stores::ResponseTab::Stream;
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                match aura_engine::connect_websocket(&url, headers, verify_ssl).await {
                    Ok((cmd_tx, mut ev_rx)) => {
                        let _ = this.update(&mut cx, |this, cx| {
                            this.state.register_ws_connection(&tab_id, cmd_tx);
                            this.state.status_message = Some(format!("WebSocket connected: {url}"));
                            cx.notify();
                        });
                        while let Some(ev) = ev_rx.recv().await {
                            let tab_id_inner = tab_id.clone();
                            let cont = this.update(&mut cx, |this, cx| {
                                match ev {
                                    aura_engine::WsEvent::Message { payload, .. } => {
                                        this.state.push_stream_message(
                                            &tab_id_inner,
                                            "in",
                                            payload,
                                        );
                                    }
                                    aura_engine::WsEvent::Closed { reason, .. } => {
                                        this.state.ws_senders.remove(&tab_id_inner);
                                        this.state.push_stream_message(
                                            &tab_id_inner,
                                            "system",
                                            format!("Closed: {reason}"),
                                        );
                                        this.state.status_message =
                                            Some(format!("WebSocket closed: {reason}"));
                                    }
                                    aura_engine::WsEvent::Error(err) => {
                                        this.state.push_stream_message(
                                            &tab_id_inner,
                                            "system",
                                            format!("Error: {err}"),
                                        );
                                    }
                                    aura_engine::WsEvent::Connected { .. } => {}
                                }
                                cx.notify();
                            });
                            if cont.is_err() {
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        let _ = this.update(&mut cx, |this, cx| {
                            this.state.status_message =
                                Some(format!("WebSocket connect failed: {e}"));
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();
    }

    fn dispatch_sse_stream(
        &mut self,
        tab_id: String,
        mut request: aura_core::model::AuraRequest,
        context: aura_core::templating::TemplateContext,
        cx: &mut Context<Self>,
    ) {
        materialize_auth_headers_and_params(&mut request, &context);
        let cancel_token = self
            .state
            .execution_service
            .begin_flight_for_tab(tab_id.clone());
        self.start_flight_timer(cx);
        self.state.status_message = Some(format!("Streaming SSE {}...", request.url));
        self.state.active_response_tab = crate::stores::ResponseTab::Stream;
        cx.notify();

        let (ev_tx, mut ev_rx) = tokio::sync::mpsc::unbounded_channel();
        let tab_id_pump = tab_id.clone();
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                while let Some(ev) = ev_rx.recv().await {
                    let tid = tab_id_pump.clone();
                    if this
                        .update(&mut cx, |this, cx| {
                            this.state.push_sse_event(&tid, ev);
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }
        })
        .detach();

        let exec_svc = self.state.execution_service.clone();
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = tokio::select! {
                    r = aura_engine::execute_sse_request(&request, &context, Some(ev_tx)) => r,
                    _ = cancel_token.cancelled() => Err(anyhow::anyhow!("SSE stream cancelled")),
                };
                exec_svc.end_flight();
                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok(resp) => {
                            let ev_count = resp.sse_events.len();
                            this.state.status_message = Some(format!(
                                "SSE completed: {} {} ({ev_count} events, {} ms)",
                                resp.status, resp.status_text, resp.duration_ms
                            ));
                            if let Some(tab) = this.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                                tab.response = Some(resp);
                            }
                        }
                        Err(e) => {
                            this.state.status_message = Some(format!("SSE failed: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn dispatch_grpc_request(
        &mut self,
        tab_id: String,
        mut request: aura_core::model::AuraRequest,
        context: aura_core::templating::TemplateContext,
        cx: &mut Context<Self>,
    ) {
        materialize_auth_headers_and_params(&mut request, &context);
        let cancel_token = self
            .state
            .execution_service
            .begin_flight_for_tab(tab_id.clone());
        self.start_flight_timer(cx);
        let schema = self.state.grpc_schemas.get(&tab_id).cloned();
        self.state.status_message = Some(format!("Calling gRPC {}...", request.url));
        self.state.active_response_tab = crate::stores::ResponseTab::Stream;
        cx.notify();

        let exec_svc = self.state.execution_service.clone();
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = tokio::select! {
                    r = aura_engine::execute_grpc_call(&request, schema.as_ref(), &context, None) => r,
                    _ = cancel_token.cancelled() => Err(anyhow::anyhow!("gRPC call cancelled")),
                };
                exec_svc.end_flight();
                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok(resp) => {
                            this.state.status_message = Some(format!(
                                "gRPC: {} ({} ms, {})",
                                resp.status_text,
                                resp.duration_ms,
                                resp.formatted_size()
                            ));
                            if let Some(tab) = this.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                                tab.response = Some(resp);
                            }
                        }
                        Err(e) => {
                            this.state.status_message = Some(format!("gRPC call failed: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Schedules a debounced auto-save for the active request tab.
    pub fn schedule_auto_save(&mut self, cx: &mut Context<Self>) {
        if !self.state.auto_save_enabled {
            return;
        }
        let active_tab_id = match self.state.tabs.get(self.state.active_tab_index) {
            Some(t) if t.is_dirty => t.id.clone(),
            _ => return,
        };

        self.auto_save_seq += 1;
        let current_seq = self.auto_save_seq;
        let delay_ms = self.state.auto_save_delay_ms;

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                let _ = this.update(&mut cx, |this, cx| {
                    if this.auto_save_seq == current_seq {
                        this.dispatch_auto_save_tab(&active_tab_id, cx);
                    }
                });
            }
        })
        .detach();
    }

    /// Dispatches a save for the active tab (manual or keyboard triggered) and persists off the main thread.
    pub fn dispatch_save_active_tab(&mut self, is_auto_save: bool, cx: &mut Context<Self>) {
        let active_tab = match self.state.tabs.get(self.state.active_tab_index) {
            Some(t) => t.clone(),
            None => return,
        };

        if !active_tab.is_dirty {
            return;
        }

        // Cancel any pending debounced auto-save timers
        self.auto_save_seq += 1;

        let srv = self.state.workspace_service.clone();
        if active_tab.is_scope_tab() {
            let scope_payload = self.state.save_active_tab_in_memory();
            if is_auto_save {
                self.state.status_message = Some(format!("Auto-saved: {}", active_tab.title));
            }
            cx.notify();
            if let Some((dir, opt)) = scope_payload {
                cx.spawn(move |_this: WeakEntity<Self>, _cx: &mut AsyncApp| async move {
                    let _ = srv.save_scope_config(&dir, opt.as_ref()).await;
                })
                .detach();
            }
            return;
        }

        if is_auto_save {
            self.state.auto_save_tab_in_memory(&active_tab.id);
        } else {
            self.state.save_active_tab_in_memory();
        }
        cx.notify();

        let request = active_tab.request.clone();
        let file_path = active_tab.file_path.clone();
        let root = self.state.workspace_store.workspace_root.clone();
        let tab_id = active_tab.id.clone();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                if let Some(path) = file_path {
                    let _ = srv.save_request_file(&path, &request).await;
                } else if let Some(r) = root {
                    let sanitized = request
                        .name
                        .replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
                    let file_name = if sanitized.ends_with(".aura") {
                        sanitized
                    } else {
                        format!("{sanitized}.aura")
                    };
                    let path = r.join(file_name);
                    if srv.save_request_file(&path, &request).await.is_ok() {
                        let _ = this.update(&mut cx, |this, cx| {
                            if let Some(tab) = this.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                                if tab.file_path.is_none() {
                                    tab.file_path = Some(path);
                                }
                            }
                            let _ = this.state.reconcile_workspace_sync();
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();
    }

    /// Dispatches auto-save for a specific tab ID off the main thread.
    pub fn dispatch_auto_save_tab(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let (saved, scope_payload) = self.state.auto_save_tab_in_memory(tab_id);
        if !saved {
            return;
        }
        let Some(tab) = self.state.tabs.iter().find(|t| t.id == tab_id).cloned() else {
            return;
        };

        cx.notify();

        let srv = self.state.workspace_service.clone();
        if let Some((dir, opt)) = scope_payload {
            cx.spawn(move |_this: WeakEntity<Self>, _cx: &mut AsyncApp| async move {
                let _ = srv.save_scope_config(&dir, opt.as_ref()).await;
            })
            .detach();
            return;
        }

        let request = tab.request.clone();
        let file_path = tab.file_path.clone();
        let root = self.state.workspace_store.workspace_root.clone();
        let tab_id_clone = tab_id.to_string();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                if let Some(path) = file_path {
                    let _ = srv.save_request_file(&path, &request).await;
                } else if let Some(r) = root {
                    let sanitized = request
                        .name
                        .replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
                    let file_name = if sanitized.ends_with(".aura") {
                        sanitized
                    } else {
                        format!("{sanitized}.aura")
                    };
                    let path = r.join(file_name);
                    if srv.save_request_file(&path, &request).await.is_ok() {
                        let _ = this.update(&mut cx, |this, cx| {
                            if let Some(tab) =
                                this.state.tabs.iter_mut().find(|t| t.id == tab_id_clone)
                            {
                                if tab.file_path.is_none() {
                                    tab.file_path = Some(path);
                                }
                            }
                            let _ = this.state.reconcile_workspace_sync();
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();
    }

    /// Launches interactive or headless OAuth 2.0 token acquisition on a background task
    /// and writes the obtained access_token / refresh_token / expires_at back into the active tab.
    pub(super) fn dispatch_oauth2_flow(&mut self, cx: &mut Context<Self>) {
        if self.state.is_oauth2_in_flight {
            self.state.status_message =
                Some("OAuth 2.0 authorization flow is already running...".to_string());
            cx.notify();
            return;
        }
        let Some(tab) = self.state.active_tab().cloned() else {
            return;
        };
        let aura_core::model::AuthConfig::OAuth2 {
            grant_type,
            token_url,
            client_id,
            client_secret,
            auth_url,
            redirect_uri,
            scope,
            username,
            password,
            use_pkce,
            ..
        } = &tab.request.auth
        else {
            return;
        };

        let ctx = self.state.active_template_context();
        let tab_id = tab.id.clone();
        let grant_type = ctx.render(grant_type);
        let auth_url = auth_url.as_ref().map(|s| ctx.render(s));
        let token_url = token_url.as_ref().map(|s| ctx.render(s));
        let client_id = client_id.as_ref().map(|s| ctx.render(s));
        let client_secret = client_secret.as_ref().map(|s| ctx.render(s));
        let redirect_uri = redirect_uri.as_ref().map(|s| ctx.render(s));
        let scope = scope.as_ref().map(|s| ctx.render(s));
        let username = username.as_ref().map(|s| ctx.render(s));
        let password = password.as_ref().map(|s| ctx.render(s));
        let use_pkce = *use_pkce;
        let (resolved_settings, _) = self
            .state
            .resolve_request_settings(&tab.request, tab.file_path.as_deref());
        let verify_ssl = resolved_settings.verify_ssl;

        self.state.is_oauth2_in_flight = true;
        self.state.status_message = Some(format!("Acquiring OAuth 2.0 token ({grant_type})..."));
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = aura_engine::run_oauth2_token_acquisition(
                    &grant_type,
                    auth_url.as_deref(),
                    token_url.as_deref(),
                    client_id.as_deref(),
                    client_secret.as_deref(),
                    redirect_uri.as_deref(),
                    scope.as_deref(),
                    username.as_deref(),
                    password.as_deref(),
                    use_pkce,
                    verify_ssl,
                )
                .await;

                let _ = this.update(&mut cx, |this, cx| {
                    this.state.is_oauth2_in_flight = false;
                    match res {
                        Ok(token_res) => {
                            this.state.apply_oauth2_token_result(&tab_id, token_res);
                            this.state.status_message =
                                Some("OAuth 2.0 access token updated".to_string());
                        }
                        Err(e) => {
                            this.state.status_message = Some(format!("OAuth 2.0 flow failed: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn dispatch_toggle_capture_proxy(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.state.capture_proxy_handle.take() {
            handle.stop();
            self.state.status_message = Some("Capture proxy stopped".to_string());
            cx.notify();
            return;
        }

        let bind_addr = if self.state.interceptor_bind_addr.trim().is_empty() {
            "127.0.0.1:8888".to_string()
        } else {
            self.state.interceptor_bind_addr.trim().to_string()
        };
        let mgr = self.state.interceptor_manager.clone();
        self.state.status_message = Some(format!("Starting capture proxy on {bind_addr}..."));
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = aura_engine::start_capture_proxy(&bind_addr, mgr).await;
                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok(handle) => {
                            let addr = handle.listen_addr.clone();
                            this.state.capture_proxy_handle = Some(handle);
                            this.state.status_message =
                                Some(format!("MITM capture proxy listening on {addr}"));
                        }
                        Err(e) => {
                            this.state.status_message =
                                Some(format!("Failed to start capture proxy: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn dispatch_toggle_mock_server(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.state.mock.server_handle.take() {
            handle.stop();
            self.state.status_message = Some("Mock server stopped".to_string());
            cx.notify();
            return;
        }

        let mut cfg = self.state.mock.config.clone();
        let raw_hp = self.state.mock.host_port.trim();
        if let Some((h, p_str)) = raw_hp.rsplit_once(':') {
            if !h.is_empty() {
                cfg.host = h.to_string();
            }
            if let Ok(p) = p_str.parse::<u16>() {
                cfg.port = p;
            }
        }
        if !self.state.mock.draft_dataset_path.trim().is_empty() {
            let ds_path = self.state.mock.draft_dataset_path.trim().to_string();
            cfg.datasets.retain(|d| d.name != "user_data");
            cfg.datasets.push(aura_core::mock::MockDatasetConfig {
                name: "user_data".to_string(),
                source: aura_core::mock::MockDatasetSource::File {
                    path: ds_path,
                    stateful_crud: true,
                    id_field: "id".to_string(),
                },
            });
        }

        let display_addr = format!("{}:{}", cfg.host, cfg.port);
        self.state.status_message = Some(format!("Starting mock server on {display_addr}..."));
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let server = aura_mock::MockServer::from_config(cfg);
                let res = server.start().await;
                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok(handle) => {
                            let addr = handle.listen_addr;
                            this.state.mock.server_handle = Some(handle);
                            this.state.status_message =
                                Some(format!("Mock server listening on http://{addr}"));
                        }
                        Err(e) => {
                            this.state.status_message =
                                Some(format!("Failed to start mock server: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

fn render_auth_tokens(
    auth: &aura_core::model::AuthConfig,
    ctx: &aura_core::templating::TemplateContext,
) -> aura_core::model::AuthConfig {
    use aura_core::model::AuthConfig;
    match auth {
        AuthConfig::Bearer { token } => AuthConfig::Bearer {
            token: ctx.render(token),
        },
        AuthConfig::Basic { username, password } => AuthConfig::Basic {
            username: ctx.render(username),
            password: ctx.render(password),
        },
        AuthConfig::ApiKey {
            key,
            value,
            in_header,
        } => AuthConfig::ApiKey {
            key: ctx.render(key),
            value: ctx.render(value),
            in_header: *in_header,
        },
        AuthConfig::OAuth2 { access_token, .. } => AuthConfig::Bearer {
            token: ctx.render(access_token),
        },
        other => other.clone(),
    }
}

fn materialize_auth_headers_and_params(
    req: &mut aura_core::model::AuraRequest,
    ctx: &aura_core::templating::TemplateContext,
) {
    let rendered = render_auth_tokens(&req.auth, ctx);
    let mut auth_headers = Vec::new();
    let mut auth_params = Vec::new();
    aura_core::security::apply_auth(&rendered, &mut auth_headers, &mut auth_params);
    for (k, v) in auth_headers {
        if !req
            .headers
            .iter()
            .any(|h| h.enabled && h.key.eq_ignore_ascii_case(&k))
        {
            req.headers.push(aura_core::model::HeaderItem::new(k, v));
        }
    }
    for (k, v) in auth_params {
        if !req.params.iter().any(|p| p.enabled && p.key == k) {
            req.params.push(aura_core::model::ParamItem::new(k, v));
        }
    }
}
