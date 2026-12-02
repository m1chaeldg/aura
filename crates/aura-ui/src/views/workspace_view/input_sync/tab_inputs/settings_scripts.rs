use crate::input_registry::InputKey;
use crate::stores::WorkspaceTab;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_active_tab_settings_and_scripts_inputs(
        &self,
        tab: &WorkspaceTab,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
    }
}
