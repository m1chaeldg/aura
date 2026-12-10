use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(in crate::views::workspace_view) fn dispatch_connect_websocket(
        &mut self,
        cx: &mut Context<Self>,
    ) {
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
        let rendered_url = ctx.render(&request.url);
        let url = aura_core::path_params::substitute_path_params(
            &rendered_url,
            &request.path_params,
            Some(&ctx),
        );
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

    pub(super) fn dispatch_sse_stream(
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

    pub(super) fn dispatch_grpc_request(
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
        let raw_request_snapshot = request.clone();
        let history_resolved_url = context.render(&request.url);
        let history_env_name = self.state.active_environment_name();
        let history_ws_name = self.state.current_workspace_name();
        let started_at = std::time::Instant::now();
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
                            this.state.status_message = Some(format!("gRPC call failed: {e}"));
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
