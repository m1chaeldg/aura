use crate::input_registry::InputKey;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_security_and_network_modal_inputs(
        &self,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let settings_searching = self.state.is_settings_modal_open
            && !self.state.settings_search_query.trim().is_empty();
        if self.state.is_security_vault_modal_open
            || (self.state.is_settings_modal_open
                && (self.state.settings_category == crate::app_state::SettingsCategory::Security
                    || settings_searching))
        {
            inputs.ensure_input(
                InputKey::KeychainService,
                &self.state.keychain_service,
                "Service (e.g. aura)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::KeychainKey,
                &self.state.keychain_key,
                "Key name",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::KeychainValue,
                &self.state.keychain_value,
                "Secret value",
                true,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::VaultAddr,
                &self.state.vault_config.vault_addr,
                "https://vault.example.com:8200",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::VaultToken,
                &self.state.vault_config.vault_token,
                "Vault token",
                true,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::VaultNamespace,
                self.state
                    .vault_config
                    .vault_namespace
                    .as_deref()
                    .unwrap_or(""),
                "Namespace (optional)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::VaultProfileName,
                &self.state.draft_vault_profile_name,
                "Profile name (e.g. prod-vault)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::VaultAwsRegion,
                &self.state.vault_config.aws_region,
                "AWS Region (e.g. us-east-1)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::AwsProfileName,
                &self.state.draft_aws_profile_name,
                "Profile name (e.g. aws-prod)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::KeePassProfileName,
                &self.state.draft_keepass_name,
                "Profile name (e.g. work-db)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::KeePassDbPath,
                &self.state.draft_keepass_db_path,
                "Path to .kdbx database",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::KeePassKeyfilePath,
                &self.state.draft_keepass_keyfile_path,
                "Keyfile path (optional)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::KeePassPassword,
                &self.state.draft_keepass_password,
                "Master password (stored in Keychain)",
                true,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::VaultAwsProfile,
                self.state.vault_config.aws_profile.as_deref().unwrap_or(""),
                "AWS Profile (default)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::DomainCertDomain,
                &self.state.draft_cert_domain,
                "*.api.example.com",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::DomainCertPath,
                &self.state.draft_cert_path,
                "Cert path (.pem/.pfx/.p12)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::DomainCertKeyPath,
                &self.state.draft_cert_key_path,
                "Key path (optional PEM)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::DomainCertPassphrase,
                &self.state.draft_cert_passphrase,
                "Passphrase",
                true,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.is_proxy_modal_open
            || (self.state.is_settings_modal_open
                && (self.state.settings_category == crate::app_state::SettingsCategory::Proxy
                    || settings_searching))
        {
            let gproxy_bypass = self.state.global_proxy.bypass_list.join("\n");
            let gproxy_port = self.state.global_proxy.port.to_string();
            inputs.ensure_input(
                InputKey::GlobalProxyHost,
                &self.state.global_proxy.host,
                "127.0.0.1 or proxy.company.com",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GlobalProxyPort,
                &gproxy_port,
                "8080",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GlobalProxyHttpUrl,
                &self.state.global_proxy.http_proxy,
                "http://localhost:8080 or socks5://localhost:1080",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GlobalProxyHttpsUrl,
                &self.state.global_proxy.https_proxy,
                "http://localhost:8080 or socks5://localhost:1080",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GlobalProxyUsername,
                &self.state.global_proxy.username,
                "Username",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GlobalProxyPassword,
                &self.state.global_proxy.password,
                "Password",
                true,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_textarea(
                InputKey::GlobalProxyBypass,
                &gproxy_bypass,
                "localhost\n127.0.0.1\n*.internal.company.com",
                window,
                cx,
                Self::handle_textarea_event,
            );
        }

        if self.state.is_settings_modal_open
            && (self.state.settings_category == crate::app_state::SettingsCategory::General
                || settings_searching)
        {
            let g_timeout = self
                .state
                .global_timeout_draft
                .clone()
                .unwrap_or_else(|| self.state.global_request_settings.timeout_ms.to_string());
            inputs.ensure_input(
                InputKey::GlobalSettingTimeout,
                &g_timeout,
                "0",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            let g_redirects = self
                .state
                .global_max_redirects_draft
                .clone()
                .unwrap_or_else(|| self.state.global_request_settings.max_redirects.to_string());
            inputs.ensure_input(
                InputKey::GlobalSettingMaxRedirects,
                &g_redirects,
                "10",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.is_cookie_modal_open {
            inputs.ensure_input(
                InputKey::CookieFilter,
                &self.state.cookie_domain_filter,
                "Filter by domain...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::CookieDraftDomain,
                &self.state.draft_cookie_domain,
                "example.com",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::CookieDraftPath,
                &self.state.draft_cookie_path,
                "/",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::CookieDraftName,
                &self.state.draft_cookie_name,
                "session_id",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::CookieDraftValue,
                &self.state.draft_cookie_value,
                "Cookie value",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.is_interceptor_modal_open {
            inputs.ensure_input(
                InputKey::InterceptorBindAddr,
                &self.state.interceptor_bind_addr,
                "127.0.0.1:8888",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::InterceptorRuleMatch,
                &self.state.draft_rule_match,
                "Match URL substring (e.g. /v1/)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::InterceptorRuleTarget,
                &self.state.draft_rule_target,
                "Rewrite replacement (optional)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }
    }
}
