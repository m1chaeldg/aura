use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use aura_core::model::{AuthConfig, BodyType};
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_active_tab_inputs(
        &self,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab) = self.state.tabs.get(self.state.active_tab_index).cloned() {
            inputs.set_editor_context(crate::editor_support::EditorContextData {
                variables: tab.variable_rows.clone(),
                query_params: tab
                    .request
                    .params
                    .iter()
                    .map(|p| (p.key.clone(), p.value.clone(), p.enabled))
                    .collect(),
                headers: tab
                    .request
                    .headers
                    .iter()
                    .map(|h| (h.key.clone(), h.value.clone(), h.enabled))
                    .collect(),
                graphql_schema: self.state.graphql_schemas.get(&tab.id).cloned(),
            });

            for (idx, a) in tab.request.scripts.assertions.iter().enumerate() {
                inputs.ensure_input(
                    InputKey::AssertExpr(idx),
                    &a.expression,
                    "res.status / res.body.id / res.duration_ms",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::AssertExpected(idx),
                    &a.expected,
                    "200 / \"value\"",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }

            for (idx, ext) in tab.request.extractors.iter().enumerate() {
                inputs.ensure_input(
                    InputKey::ExtractorVar(idx),
                    &ext.variable,
                    "var_name",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::ExtractorExpr(idx),
                    &ext.expression,
                    "$.data.token / regex / header",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }

            for (idx, p) in tab.request.params.iter().enumerate() {
                inputs.ensure_input(
                    InputKey::ParamKey(idx),
                    &p.key,
                    "Key",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::ParamValue(idx),
                    &p.value,
                    "Value",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }

            for (idx, h) in tab.request.headers.iter().enumerate() {
                inputs.ensure_input(
                    InputKey::HeaderKey(idx),
                    &h.key,
                    "Header Name",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::HeaderValue(idx),
                    &h.value,
                    "Header Value",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }

            for (idx, (k, v, _)) in tab.variable_rows.iter().enumerate() {
                inputs.ensure_input(
                    InputKey::VariableKey(idx),
                    k,
                    "Variable Name",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::VariableValue(idx),
                    v,
                    "Variable Value",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }

            let (resolved_settings, _) = self.state.resolve_active_request_settings();
            let timeout_str = self
                .state
                .setting_timeout_draft
                .clone()
                .unwrap_or_else(|| resolved_settings.timeout_ms.to_string());
            inputs.ensure_input(
                InputKey::SettingTimeout,
                &timeout_str,
                "30000",
                false,
                window,
                cx,
                Self::handle_input_event,
            );

            let max_redirects_str = self
                .state
                .setting_max_redirects_draft
                .clone()
                .unwrap_or_else(|| resolved_settings.max_redirects.to_string());
            inputs.ensure_input(
                InputKey::SettingMaxRedirects,
                &max_redirects_str,
                "10",
                false,
                window,
                cx,
                Self::handle_input_event,
            );

            match &tab.request.body {
                BodyType::Json(s) => {
                    inputs.ensure_editor(
                        InputKey::BodyText,
                        s,
                        "// Click or type to edit JSON body...",
                        "json",
                        window,
                        cx,
                        Self::handle_editor_event,
                    );
                }
                BodyType::Xml(s) => {
                    inputs.ensure_editor(
                        InputKey::BodyText,
                        s,
                        "<!-- Click or type to edit XML body... -->",
                        "html",
                        window,
                        cx,
                        Self::handle_editor_event,
                    );
                }
                BodyType::Text(s) => {
                    inputs.ensure_editor(
                        InputKey::BodyText,
                        s,
                        "// Click or type to edit request body...",
                        "plaintext",
                        window,
                        cx,
                        Self::handle_editor_event,
                    );
                }
                BodyType::Raw { content, .. } => {
                    inputs.ensure_editor(
                        InputKey::BodyText,
                        content,
                        "// Click or type to edit raw body...",
                        "plaintext",
                        window,
                        cx,
                        Self::handle_editor_event,
                    );
                }
                BodyType::GraphQL { query, variables } => {
                    inputs.ensure_editor(
                        InputKey::GraphQLQuery,
                        query,
                        "query {\n  \n}",
                        "plaintext",
                        window,
                        cx,
                        Self::handle_editor_event,
                    );
                    inputs.ensure_editor(
                        InputKey::GraphQLVariables,
                        variables,
                        "{}",
                        "json",
                        window,
                        cx,
                        Self::handle_editor_event,
                    );
                }
                BodyType::FormUrlEncoded(items) => {
                    for (idx, item) in items.iter().enumerate() {
                        inputs.ensure_input(
                            InputKey::FormParamKey(idx),
                            &item.key,
                            "Field Key",
                            false,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                        inputs.ensure_input(
                            InputKey::FormParamValue(idx),
                            &item.value,
                            "Field Value",
                            false,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                BodyType::Form(map) => {
                    for (idx, (k, v)) in map.iter().enumerate() {
                        inputs.ensure_input(
                            InputKey::FormParamKey(idx),
                            k,
                            "Field Key",
                            false,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                        inputs.ensure_input(
                            InputKey::FormParamValue(idx),
                            v,
                            "Field Value",
                            false,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                _ => {}
            }

            match &tab.request.auth {
                AuthConfig::Bearer { token } => {
                    inputs.ensure_input(
                        InputKey::AuthBearerToken,
                        token,
                        "Enter Bearer token or paste JWT here...",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                }
                AuthConfig::Basic { username, password } => {
                    inputs.ensure_input(
                        InputKey::AuthBasicUsername,
                        username,
                        "Enter username...",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                    inputs.ensure_input(
                        InputKey::AuthBasicPassword,
                        password,
                        "Enter password...",
                        true,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                }
                AuthConfig::ApiKey { key, value, .. } => {
                    inputs.ensure_input(
                        InputKey::AuthApiKeyName,
                        key,
                        "e.g. X-API-Key",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                    inputs.ensure_input(
                        InputKey::AuthApiKeyValue,
                        value,
                        "secret_key_123...",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                }
                AuthConfig::AwsSigV4 {
                    use_profile: _,
                    profile,
                    credentials_path,
                    access_key,
                    secret_key,
                    region,
                    service,
                    session_token,
                } => {
                    let fields = [
                        (0, access_key.as_str(), "Enter Access Key..."),
                        (1, secret_key.as_str(), "Enter Secret Key..."),
                        (2, region.as_str(), "us-east-1"),
                        (3, service.as_str(), "execute-api"),
                        (
                            4,
                            session_token.as_deref().unwrap_or(""),
                            "Enter Session Token...",
                        ),
                        (5, profile.as_str(), "default"),
                        (
                            6,
                            credentials_path.as_deref().unwrap_or(""),
                            "~/.aws/credentials",
                        ),
                    ];
                    for (idx, val, ph) in fields {
                        inputs.ensure_input(
                            InputKey::AuthAwsField(idx),
                            val,
                            ph,
                            false,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::OAuth2 {
                    grant_type,
                    access_token,
                    token_url,
                    client_id,
                    client_secret,
                    auth_url,
                    redirect_uri,
                    scope,
                    username,
                    password,
                    ..
                } => {
                    let fields = [
                        (0, access_token.as_str(), "Enter Access Token...", false),
                        (
                            1,
                            grant_type.as_str(),
                            "authorization_code | client_credentials | password | implicit",
                            false,
                        ),
                        (
                            2,
                            token_url.as_deref().unwrap_or(""),
                            "https://auth.example.com/oauth/token",
                            false,
                        ),
                        (
                            3,
                            client_id.as_deref().unwrap_or(""),
                            "Enter Client ID...",
                            false,
                        ),
                        (
                            4,
                            client_secret.as_deref().unwrap_or(""),
                            "Enter Client Secret...",
                            true,
                        ),
                        (
                            5,
                            auth_url.as_deref().unwrap_or(""),
                            "https://auth.example.com/authorize",
                            false,
                        ),
                        (
                            6,
                            redirect_uri.as_deref().unwrap_or(""),
                            "http://127.0.0.1:8765/callback",
                            false,
                        ),
                        (7, scope.as_deref().unwrap_or(""), "read write", false),
                        (
                            8,
                            username.as_deref().unwrap_or(""),
                            "Resource owner username",
                            false,
                        ),
                        (
                            9,
                            password.as_deref().unwrap_or(""),
                            "Resource owner password",
                            true,
                        ),
                    ];
                    for (idx, val, ph, masked) in fields {
                        inputs.ensure_input(
                            InputKey::AuthOAuth2Field(idx),
                            val,
                            ph,
                            masked,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::Digest {
                    username,
                    password,
                    realm,
                    nonce,
                    qop,
                    algorithm,
                } => {
                    let fields = [
                        (0, username.as_str(), "Digest username", false),
                        (1, password.as_str(), "Digest password", true),
                        (
                            2,
                            realm.as_deref().unwrap_or(""),
                            "Auto from 401 WWW-Authenticate",
                            false,
                        ),
                        (
                            3,
                            nonce.as_deref().unwrap_or(""),
                            "Auto from 401 WWW-Authenticate",
                            false,
                        ),
                        (4, qop.as_deref().unwrap_or(""), "auth", false),
                        (
                            5,
                            algorithm.as_deref().unwrap_or(""),
                            "MD5 | MD5-sess | SHA-256",
                            false,
                        ),
                    ];
                    for (idx, val, ph, masked) in fields {
                        inputs.ensure_input(
                            InputKey::AuthSchemeField(idx),
                            val,
                            ph,
                            masked,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::Ntlm {
                    username,
                    password,
                    domain,
                    workstation,
                } => {
                    let fields = [
                        (0, username.as_str(), "NTLM username", false),
                        (1, password.as_str(), "NTLM password", true),
                        (2, domain.as_str(), "DOMAIN (optional)", false),
                        (3, workstation.as_str(), "WORKSTATION", false),
                    ];
                    for (idx, val, ph, masked) in fields {
                        inputs.ensure_input(
                            InputKey::AuthSchemeField(idx),
                            val,
                            ph,
                            masked,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::OAuth1 {
                    consumer_key,
                    consumer_secret,
                    token,
                    token_secret,
                    callback_url,
                    realm,
                    ..
                } => {
                    let fields = [
                        (0, consumer_key.as_str(), "Consumer Key", false),
                        (1, consumer_secret.as_str(), "Consumer Secret", true),
                        (2, token.as_str(), "Access Token (optional)", false),
                        (3, token_secret.as_str(), "Token Secret (optional)", true),
                        (
                            4,
                            callback_url.as_deref().unwrap_or(""),
                            "Callback URL (optional)",
                            false,
                        ),
                        (5, realm.as_deref().unwrap_or(""), "Realm (optional)", false),
                    ];
                    for (idx, val, ph, masked) in fields {
                        inputs.ensure_input(
                            InputKey::AuthSchemeField(idx),
                            val,
                            ph,
                            masked,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::Hawk {
                    id,
                    key,
                    ext,
                    app,
                    dlg,
                    ..
                } => {
                    let fields = [
                        (0, id.as_str(), "Hawk Auth ID", false),
                        (1, key.as_str(), "Hawk Auth Key", true),
                        (
                            2,
                            ext.as_deref().unwrap_or(""),
                            "App-specific data (ext)",
                            false,
                        ),
                        (
                            3,
                            app.as_deref().unwrap_or(""),
                            "Application ID (app)",
                            false,
                        ),
                        (4, dlg.as_deref().unwrap_or(""), "Delegated By (dlg)", false),
                    ];
                    for (idx, val, ph, masked) in fields {
                        inputs.ensure_input(
                            InputKey::AuthSchemeField(idx),
                            val,
                            ph,
                            masked,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::AkamaiEdgeGrid {
                    client_token,
                    client_secret,
                    access_token,
                    max_body,
                } => {
                    let max_b = max_body.to_string();
                    let fields = [
                        (0, client_token.as_str(), "Client Token", false),
                        (1, client_secret.as_str(), "Client Secret", true),
                        (2, access_token.as_str(), "Access Token", false),
                        (3, max_b.as_str(), "131072", false),
                    ];
                    for (idx, val, ph, masked) in fields {
                        inputs.ensure_input(
                            InputKey::AuthSchemeField(idx),
                            val,
                            ph,
                            masked,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::Wsse {
                    username, password, ..
                } => {
                    let fields = [
                        (0, username.as_str(), "WSSE Username", false),
                        (1, password.as_str(), "WSSE Password", true),
                    ];
                    for (idx, val, ph, masked) in fields {
                        inputs.ensure_input(
                            InputKey::AuthSchemeField(idx),
                            val,
                            ph,
                            masked,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                    }
                }
                AuthConfig::None | AuthConfig::Inherit => {}
            }

            // Per-request mTLS client certificate fields
            let req_cert = tab.request.settings.client_cert.as_ref();
            let cert_fields = [
                (
                    0,
                    req_cert.map(|c| c.cert_path.as_str()).unwrap_or(""),
                    "Path to .pem, .pfx, or .p12 certificate",
                    false,
                ),
                (
                    1,
                    req_cert.and_then(|c| c.key_path.as_deref()).unwrap_or(""),
                    "Path to PEM private key (optional)",
                    false,
                ),
                (
                    2,
                    req_cert.and_then(|c| c.passphrase.as_deref()).unwrap_or(""),
                    "PKCS#12 passphrase (optional)",
                    true,
                ),
            ];
            for (idx, val, ph, masked) in cert_fields {
                inputs.ensure_input(
                    InputKey::SettingCertField(idx),
                    val,
                    ph,
                    masked,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }

            // Per-request proxy fields
            let req_proxy = tab.request.settings.proxy.as_ref();
            let req_proxy_port = req_proxy
                .map(|p| p.port.to_string())
                .unwrap_or_else(|| "8080".to_string());
            let req_proxy_bypass = req_proxy
                .map(|p| p.bypass_list.join(", "))
                .unwrap_or_default();
            let proxy_fields = [
                (
                    0,
                    req_proxy.map(|p| p.host.as_str()).unwrap_or(""),
                    "127.0.0.1 or proxy.corp.local",
                    false,
                ),
                (1, req_proxy_port.as_str(), "8080", false),
                (
                    2,
                    req_proxy.map(|p| p.username.as_str()).unwrap_or(""),
                    "Proxy username",
                    false,
                ),
                (
                    3,
                    req_proxy.map(|p| p.password.as_str()).unwrap_or(""),
                    "Proxy password",
                    true,
                ),
                (
                    4,
                    req_proxy_bypass.as_str(),
                    "localhost, 127.0.0.1, *.local",
                    false,
                ),
            ];
            for (idx, val, ph, masked) in proxy_fields {
                inputs.ensure_input(
                    InputKey::SettingProxyField(idx),
                    val,
                    ph,
                    masked,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }

            inputs.ensure_editor(
                InputKey::PreRequestScript,
                &tab.request.scripts.pre_request,
                "// Write pre-request script here...",
                InputKey::PreRequestScript
                    .editor_language()
                    .unwrap_or("javascript"),
                window,
                cx,
                Self::handle_editor_event,
            );
            inputs.ensure_editor(
                InputKey::PostResponseScript,
                &tab.request.scripts.post_response,
                "// Write post-response script here...",
                InputKey::PostResponseScript
                    .editor_language()
                    .unwrap_or("javascript"),
                window,
                cx,
                Self::handle_editor_event,
            );
            inputs.ensure_editor(
                InputKey::TestScript,
                &tab.request.scripts.tests,
                "// Write Jasmine/Chai assertions...",
                InputKey::TestScript
                    .editor_language()
                    .unwrap_or("javascript"),
                window,
                cx,
                Self::handle_editor_event,
            );

            let spec_val = tab
                .spec_buffer
                .clone()
                .unwrap_or_else(|| aura_parser::request_to_spec(&tab.request));
            inputs.ensure_editor(
                InputKey::SpecText,
                &spec_val,
                "# Empty .aura specification...",
                InputKey::SpecText.editor_language().unwrap_or("toml"),
                window,
                cx,
                Self::handle_editor_event,
            );

            // Protocol-specific controls (WebSocket, gRPC, SOAP)
            inputs.ensure_editor(
                InputKey::WsMessageInput,
                &self.state.ws_composer_text,
                "{\"event\": \"ping\"}",
                "json",
                window,
                cx,
                Self::handle_editor_event,
            );
            inputs.ensure_input(
                InputKey::WsTemplateName,
                &self.state.ws_template_name,
                "Template name...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            let grpc_svc = tab
                .request
                .grpc
                .as_ref()
                .map(|g| g.service.as_str())
                .unwrap_or("");
            let grpc_mth = tab
                .request
                .grpc
                .as_ref()
                .map(|g| g.method.as_str())
                .unwrap_or("");
            let grpc_payload = tab
                .request
                .grpc
                .as_ref()
                .map(|g| g.payload.as_str())
                .unwrap_or("{}");
            inputs.ensure_input(
                InputKey::GrpcService,
                grpc_svc,
                "e.g. helloworld.Greeter",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GrpcMethod,
                grpc_mth,
                "e.g. SayHello",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_editor(
                InputKey::GrpcPayload,
                grpc_payload,
                "{\"name\": \"Aura\"}",
                "json",
                window,
                cx,
                Self::handle_editor_event,
            );
            inputs.ensure_input(
                InputKey::SoapOperation,
                &self.state.soap_operation,
                "Operation name",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::SoapNamespace,
                &self.state.soap_namespace,
                "http://tempuri.org/",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::SoapAction,
                &self.state.soap_action,
                "SOAPAction URI (optional)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );

            if let Some(ref resp) = tab.response {
                let content_type = resp
                    .headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                    .map(|(_, v)| v.as_str());
                let detected_lang =
                    crate::services::FormatService::detect_language(&resp.body, content_type);
                let effective_lang = self
                    .state
                    .response_language_override
                    .unwrap_or(detected_lang);
                let body_formatted = crate::services::FormatService::format_response_body(
                    &resp.body,
                    effective_lang,
                    self.state.active_body_mode,
                );
                let body_display = if body_formatted.is_empty() {
                    "// Response body is empty".to_string()
                } else {
                    body_formatted
                };
                inputs.ensure_readonly_editor(
                    InputKey::ResponseBody,
                    &body_display,
                    "",
                    effective_lang.tree_sitter_language(),
                    self.state.response_soft_wrap,
                    window,
                    cx,
                );

                let mut raw_http = format!("HTTP/1.1 {} {}\n", resp.status, resp.status_text);
                let mut header_entries: Vec<_> = resp.headers.iter().collect();
                header_entries.sort_by_key(|(k, _)| (*k).clone());
                for (k, v) in header_entries {
                    raw_http.push_str(&format!("{}: {}\n", k, v));
                }
                raw_http.push('\n');
                raw_http.push_str(&resp.body);
                inputs.ensure_readonly_editor(
                    InputKey::ResponseRaw,
                    &raw_http,
                    "",
                    "text",
                    self.state.response_soft_wrap,
                    window,
                    cx,
                );

                let tests_text = crate::views::ResponsePaneView::format_tests_text(resp);
                inputs.ensure_readonly_editor(
                    InputKey::ResponseTests,
                    &tests_text,
                    "",
                    "text",
                    self.state.response_soft_wrap,
                    window,
                    cx,
                );

                let console_text = crate::views::ResponsePaneView::format_console_text(resp);
                inputs.ensure_readonly_editor(
                    InputKey::ResponseConsole,
                    &console_text,
                    "",
                    "text",
                    self.state.response_soft_wrap,
                    window,
                    cx,
                );

                inputs.ensure_input(
                    InputKey::ResponseTableSearch,
                    &self.state.response_table_search,
                    "Filter rows...",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }
        }
    }
}
