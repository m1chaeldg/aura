use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    /// Launches interactive or headless OAuth 2.0 token acquisition on a background task
    /// and writes the obtained access_token / refresh_token / expires_at back into the active tab.
    pub(in crate::views::workspace_view) fn dispatch_oauth2_flow(
        &mut self,
        cx: &mut Context<Self>,
    ) {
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

    pub(in crate::views::workspace_view) fn dispatch_toggle_capture_proxy(
        &mut self,
        cx: &mut Context<Self>,
    ) {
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

    pub(in crate::views::workspace_view) fn dispatch_toggle_mock_server(
        &mut self,
        cx: &mut Context<Self>,
    ) {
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
