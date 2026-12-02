use crate::input_registry::InputKey;
use crate::stores::WorkspaceTab;
use crate::views::workspace_view::AuraWorkspaceView;
use aura_core::model::AuthConfig;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_active_tab_auth_inputs(
        &self,
        tab: &WorkspaceTab,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
    }
}
