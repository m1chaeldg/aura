use crate::input_registry::InputKey;
use crate::views::workspace_view::AuraWorkspaceView;
use crate::views::RequestEditorAction;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn handle_auth_settings_editor_action(
        &mut self,
        action: &RequestEditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match action {
            RequestEditorAction::ToggleApiKeyPlacement(in_header) => {
                if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index) {
                    if let aura_core::model::AuthConfig::ApiKey {
                        in_header: ref mut h,
                        ..
                    } = tab.request.auth
                    {
                        *h = *in_header;
                        tab.mark_dirty(true);
                    }
                }
            }
            RequestEditorAction::ToggleAwsUseProfile(use_profile) => {
                self.state.set_aws_use_profile(*use_profile);
            }
            RequestEditorAction::SetOAuth2GrantType(grant) => {
                self.state.set_oauth2_grant_type(grant);
            }
            RequestEditorAction::ToggleOAuth2Pkce => {
                self.state.toggle_oauth2_pkce();
            }
            RequestEditorAction::ToggleOAuth2AutoRefresh => {
                self.state.toggle_oauth2_auto_refresh();
            }
            RequestEditorAction::StartOAuth2Flow => {
                self.dispatch_oauth2_flow(cx);
            }
            RequestEditorAction::SetOAuth1SigMethod(m) => {
                self.state.set_oauth1_sig_method(m);
            }
            RequestEditorAction::ToggleOAuth1Query => {
                self.state.toggle_oauth1_add_to_query();
            }
            RequestEditorAction::SetHawkAlgorithm(alg) => {
                self.state.set_hawk_algorithm(alg);
            }
            RequestEditorAction::ToggleWsseDigest => {
                self.state.toggle_wsse_digest();
            }
            RequestEditorAction::ToggleRequestCertEnabled => {
                self.state.toggle_request_cert_enabled();
            }
            RequestEditorAction::OpenSecurityVaultModal => {
                self.state.is_security_vault_modal_open = true;
            }
            RequestEditorAction::ToggleRequestProxyEnabled => {
                self.state.toggle_request_proxy_enabled();
            }
            RequestEditorAction::SetRequestProxyProtocol(proto) => {
                self.state.set_request_proxy_protocol(*proto);
            }
            RequestEditorAction::ToggleRequestProxyAuth => {
                self.state.toggle_request_proxy_auth();
            }
            RequestEditorAction::OpenGlobalProxyModal => {
                self.state.is_proxy_modal_open = true;
            }
            RequestEditorAction::FocusSpec => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::SpecText));
            }
            RequestEditorAction::FormatSpec => {
                if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index) {
                    tab.ensure_spec_buffer();
                    tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                    tab.spec_error = None;
                    tab.mark_dirty(true);
                }
            }
            RequestEditorAction::CopySpec => {
                if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index) {
                    tab.ensure_spec_buffer();
                    if let Some(content) = &tab.spec_buffer {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(content.clone()));
                        self.state.status_message =
                            Some("Copied Aura spec to clipboard".to_string());
                    }
                }
            }
            RequestEditorAction::PasteSpec => {
                if let Some(item) = cx.read_from_clipboard() {
                    if let Some(text) = item.text() {
                        if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index) {
                            tab.update_spec_buffer(text);
                            self.state.status_message =
                                Some("Pasted spec from clipboard".to_string());
                        }
                    }
                }
            }
            RequestEditorAction::RevertSpec => {
                if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index) {
                    tab.revert_spec_buffer();
                }
            }
            RequestEditorAction::AddVariableDirect => {
                self.state.add_variable_row();
                let new_idx = self
                    .state
                    .tabs
                    .get(self.state.active_tab_index)
                    .map(|t| t.variable_rows.len().saturating_sub(1))
                    .unwrap_or(0);
                self.state.set_active_input(Some(
                    crate::app_state::ActiveInputTarget::VariableKey(new_idx),
                ));
            }
            RequestEditorAction::ToggleVariable(idx) => {
                self.state.toggle_variable_row(*idx);
            }
            RequestEditorAction::RemoveVariable(idx) => {
                self.state.remove_variable_row(*idx);
            }
            RequestEditorAction::ToggleSettingFollowRedirects => {
                self.state.toggle_setting_follow_redirects();
            }
            RequestEditorAction::ToggleSettingVerifySsl => {
                self.state.toggle_setting_verify_ssl();
            }
            RequestEditorAction::ToggleSettingInheritAuth => {
                self.state.toggle_setting_inherit_auth();
            }
            RequestEditorAction::ResetSettingTimeout => {
                self.state.reset_setting_timeout();
                let (resolved, _) = self.state.resolve_active_request_settings();
                if let Some(input) = self.inputs.get_input(&InputKey::SettingTimeout) {
                    input.update(cx, |s, cx| {
                        s.set_value(resolved.timeout_ms.to_string(), window, cx)
                    });
                }
            }
            RequestEditorAction::ResetSettingMaxRedirects => {
                self.state.reset_setting_max_redirects();
                let (resolved, _) = self.state.resolve_active_request_settings();
                if let Some(input) = self.inputs.get_input(&InputKey::SettingMaxRedirects) {
                    input.update(cx, |s, cx| {
                        s.set_value(resolved.max_redirects.to_string(), window, cx)
                    });
                }
            }
            RequestEditorAction::ResetSettingFollowRedirects => {
                self.state.reset_setting_follow_redirects();
            }
            RequestEditorAction::ResetSettingVerifySsl => {
                self.state.reset_setting_verify_ssl();
            }
            _ => return false,
        }
        true
    }
}
