use crate::input_registry::InputKey;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn handle_untargeted_input_change(
        &mut self,
        key: &InputKey,
        val: String,
        cx: &mut Context<Self>,
    ) {
        match key {
            InputKey::CommandPaletteSearch => {
                self.state.command_palette_search = val;
                self.state.selected_palette_index = 0;
            }
            InputKey::HistorySearch => {
                self.state.history_store.search_query = val;
            }
            InputKey::RenameDialog => {
                self.state.update_rename_text(val);
            }
            InputKey::MoveToSearch => {
                self.state.update_move_to_search(val);
            }
            InputKey::InlineRename => {
                if let Some(ref mut ir) = self.state.inline_rename {
                    ir.current_value = val;
                }
            }
            InputKey::EditorDialogField(idx) => {
                Self::set_editor_dialog_field(&mut self.state.editor_dialog, *idx, val);
            }
            InputKey::ResponseTableSearch => {
                self.state.set_response_table_search(val);
            }
            InputKey::EnvName => {
                if let Some(ref mut env_ed) = self.state.environment_editor {
                    if let Some(draft) = env_ed.current_mut() {
                        if draft.profile.name != val {
                            draft.profile.name = val;
                            draft.is_dirty = true;
                            env_ed.last_saved_message = None;
                        }
                    }
                }
            }
            InputKey::EnvAwsProfile => {
                if let Some(ref mut env_ed) = self.state.environment_editor {
                    env_ed.aws_profile_input = val;
                }
            }
            InputKey::EnvVarKey(idx) => {
                if let Some(ref mut env_ed) = self.state.environment_editor {
                    if let Some(draft) = env_ed.current_mut() {
                        if let Some(v) = draft.profile.variables.get_mut(*idx) {
                            if v.key != val {
                                v.key = val;
                                draft.is_dirty = true;
                                env_ed.last_saved_message = None;
                            }
                        }
                    }
                }
            }
            InputKey::EnvVarValue(idx) => {
                if let Some(ref mut env_ed) = self.state.environment_editor {
                    if let Some(draft) = env_ed.current_mut() {
                        if let Some(v) = draft.profile.variables.get_mut(*idx) {
                            if v.value != val {
                                v.value = val;
                                draft.is_dirty = true;
                                env_ed.last_saved_message = None;
                            }
                        }
                    }
                }
            }
            InputKey::WsTemplateName => {
                self.state.ws_template_name = val;
            }
            InputKey::GrpcService => {
                if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index) {
                    let cfg = tab
                        .request
                        .grpc
                        .get_or_insert_with(aura_core::model::GrpcConfig::default);
                    cfg.service = val;
                    tab.mark_dirty(true);
                    tab.sync_spec_from_request();
                }
            }
            InputKey::GrpcMethod => {
                if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index) {
                    let cfg = tab
                        .request
                        .grpc
                        .get_or_insert_with(aura_core::model::GrpcConfig::default);
                    cfg.method = val;
                    tab.mark_dirty(true);
                    tab.sync_spec_from_request();
                }
            }
            InputKey::SoapOperation => {
                self.state.soap_operation = val;
            }
            InputKey::SoapNamespace => {
                self.state.soap_namespace = val;
            }
            InputKey::SoapAction => {
                self.state.soap_action = val;
            }
            InputKey::VaultAddr => {
                self.state.vault_config.vault_addr = val;
            }
            InputKey::VaultToken => {
                self.state.vault_config.vault_token = val;
            }
            InputKey::VaultNamespace => {
                self.state.vault_config.vault_namespace = if val.trim().is_empty() {
                    None
                } else {
                    Some(val)
                };
            }
            InputKey::VaultAwsRegion => {
                self.state.vault_config.aws_region = val;
            }
            InputKey::VaultAwsProfile => {
                self.state.vault_config.aws_profile = if val.trim().is_empty() {
                    None
                } else {
                    Some(val)
                };
            }
            InputKey::VaultProfileName => {
                self.state.draft_vault_profile_name = val;
            }
            InputKey::AwsProfileName => {
                self.state.draft_aws_profile_name = val;
            }
            InputKey::KeePassProfileName => {
                self.state.draft_keepass_name = val;
            }
            InputKey::KeePassDbPath => {
                self.state.draft_keepass_db_path = val;
            }
            InputKey::KeePassKeyfilePath => {
                self.state.draft_keepass_keyfile_path = val;
            }
            InputKey::KeePassPassword => {
                self.state.draft_keepass_password = val;
            }
            InputKey::KeychainService => {
                self.state.keychain_service = val;
            }
            InputKey::KeychainKey => {
                self.state.keychain_key = val;
            }
            InputKey::KeychainValue => {
                self.state.keychain_value = val;
            }
            InputKey::DomainCertDomain => {
                self.state.draft_cert_domain = val;
            }
            InputKey::DomainCertPath => {
                self.state.draft_cert_path = val;
            }
            InputKey::DomainCertKeyPath => {
                self.state.draft_cert_key_path = val;
            }
            InputKey::DomainCertPassphrase => {
                self.state.draft_cert_passphrase = val;
            }
            InputKey::SettingsSearch => {
                self.state.settings_search_query = val;
            }
            InputKey::GlobalProxyHost => {
                self.state.set_global_proxy_host(val);
            }
            InputKey::GlobalProxyPort => {
                self.state.set_global_proxy_port(val);
            }
            InputKey::GlobalProxyHttpUrl => {
                self.state.set_global_proxy_http_url(val);
            }
            InputKey::GlobalProxyHttpsUrl => {
                self.state.set_global_proxy_https_url(val);
            }
            InputKey::GlobalProxyUsername => {
                self.state.global_proxy.username = val;
                self.state.persist_network_preferences();
            }
            InputKey::GlobalProxyPassword => {
                self.state.global_proxy.password = val;
                self.state.persist_network_preferences();
            }
            InputKey::GlobalProxyBypass => {
                self.state.set_global_proxy_bypass_csv(&val);
            }
            InputKey::GlobalSettingTimeout => {
                if self.state.update_global_setting_timeout(&val) {
                    self.save_preferences_sync();
                }
            }
            InputKey::GlobalSettingMaxRedirects => {
                if self.state.update_global_setting_max_redirects(&val) {
                    self.save_preferences_sync();
                }
            }
            InputKey::CookieFilter => {
                self.state.cookie_domain_filter = val;
            }
            InputKey::CookieDraftDomain => {
                self.state.draft_cookie_domain = val;
            }
            InputKey::CookieDraftPath => {
                self.state.draft_cookie_path = val;
            }
            InputKey::CookieDraftName => {
                self.state.draft_cookie_name = val;
            }
            InputKey::CookieDraftValue => {
                self.state.draft_cookie_value = val;
            }
            InputKey::InterceptorBindAddr => {
                self.state.interceptor_bind_addr = val;
            }
            InputKey::InterceptorRuleMatch => {
                self.state.draft_rule_match = val;
            }
            InputKey::InterceptorRuleTarget => {
                self.state.draft_rule_target = val;
            }
            InputKey::MockHostPort => {
                self.state.mock.host_port = val;
            }
            InputKey::MockPassthroughUrl => {
                self.state.mock.passthrough_url = val.clone();
                if matches!(
                    self.state.mock.config.unmatched,
                    aura_core::mock::MockUnmatchedPolicy::ProxyPassthrough { .. }
                ) {
                    self.state.mock.config.unmatched =
                        aura_core::mock::MockUnmatchedPolicy::ProxyPassthrough {
                            target_base_url: val,
                        };
                    self.state.sync_mock_ui_to_toml();
                }
            }
            InputKey::MockProfileName => {
                self.state.mock.new_profile_name = val;
            }
            InputKey::MockSearch => {
                self.state.mock.search_query = val;
            }
            InputKey::MockRuleName => {
                self.state.mock.rule_name = val.clone();
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                        r.name = val;
                        self.state.sync_mock_ui_to_toml();
                    }
                }
            }
            InputKey::MockRuleMethods => {
                self.state.mock.rule_methods = val.clone();
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                        r.rule.methods = val
                            .split(',')
                            .map(|s| s.trim().to_uppercase())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.state.sync_mock_ui_to_toml();
                    }
                }
            }
            InputKey::MockRulePath => {
                self.state.mock.rule_path = val.clone();
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                        use aura_core::mock::MockPathMatcher;
                        r.rule.path = match &r.rule.path {
                            MockPathMatcher::Exact(_) => MockPathMatcher::Exact(val),
                            MockPathMatcher::Pattern(_) => MockPathMatcher::Pattern(val),
                            MockPathMatcher::Regex(_) => MockPathMatcher::Regex(val),
                        };
                        self.state.sync_mock_ui_to_toml();
                    }
                }
            }
            InputKey::MockRuleStatus => {
                self.state.mock.rule_status = val.clone();
                if let Ok(code) = val.trim().parse::<u16>() {
                    if let Some(idx) = self.state.mock.selected_rule_idx {
                        if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                            r.response.status = code;
                            self.state.sync_mock_ui_to_toml();
                        }
                    }
                }
            }
            InputKey::MockRuleDelay => {
                self.state.mock.rule_delay_ms = val.clone();
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                        r.response.delay_ms = val.trim().parse::<u64>().ok().filter(|&d| d > 0);
                        self.state.sync_mock_ui_to_toml();
                    }
                }
            }
            InputKey::MockRuleBody => {
                self.state.mock.rule_body = val.clone();
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                        if r.response.mode == aura_core::mock::MockResponseMode::Script {
                            r.response.script = val;
                        } else {
                            r.response.body = val;
                        }
                        self.state.sync_mock_ui_to_toml();
                    }
                }
            }
            InputKey::MockRuleFilePath => {
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    self.state.set_mock_rule_file_path(idx, val);
                } else {
                    self.state.mock.rule_file_path = val;
                }
            }
            InputKey::MockRuleDatasetName => {
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    self.state.set_mock_rule_dataset_name(idx, val);
                } else {
                    self.state.mock.rule_dataset_name = val;
                }
            }
            InputKey::MockRuleDatasetIdField => {
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    self.state.set_mock_dataset_id_field(idx, val);
                } else {
                    self.state.mock.rule_dataset_id_field = val;
                }
            }
            InputKey::MockRuleHeaderKey => {
                self.state.mock.rule_header_key = val;
            }
            InputKey::MockRuleHeaderVal => {
                self.state.mock.rule_header_val = val;
            }
            InputKey::MockCondProperty(cond_idx) => {
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                        if let Some(when) = &mut r.rule.when {
                            if let Some(aura_core::mock::MockConditionNode::Leaf(c)) =
                                when.conditions.get_mut(*cond_idx)
                            {
                                c.property = val;
                                self.state.sync_mock_ui_to_toml();
                            }
                        }
                    }
                }
            }
            InputKey::MockCondValue(cond_idx) => {
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    if let Some(r) = self.state.mock.config.routes.get_mut(idx) {
                        if let Some(when) = &mut r.rule.when {
                            if let Some(aura_core::mock::MockConditionNode::Leaf(c)) =
                                when.conditions.get_mut(*cond_idx)
                            {
                                c.value = val;
                                self.state.sync_mock_ui_to_toml();
                            }
                        }
                    }
                }
            }
            InputKey::MockTomlCode => {
                self.state.sync_mock_toml_to_ui(val);
            }
            InputKey::MockDraftDatasetPath => {
                if let Some(idx) = self.state.mock.selected_rule_idx {
                    self.state.set_mock_rule_dataset_file_path(idx, val);
                } else {
                    self.state.mock.draft_dataset_path = val;
                }
            }
            InputKey::GitCommitMessage => {
                self.state.git.commit_message = val;
            }
            InputKey::GitNewBranchName => {
                self.state.git.new_branch_name = val;
            }
            _ => self.handle_load_and_ai_input_change(key, val, cx),
        }
    }
}
