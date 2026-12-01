use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_modal_inputs(
        &self,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.is_log_viewer_open && self.state.is_log_viewer_text_mode {
            let log_text = self.state.format_filtered_logs_text();
            inputs.ensure_textarea(
                InputKey::LogViewerText,
                &log_text,
                "No log entries matching criteria.",
                window,
                cx,
                Self::handle_textarea_event,
            );
        }

        if let Some(ref env_ed) = self.state.environment_editor {
            if let Some(draft) = env_ed.current() {
                match draft.mode {
                    crate::app_state::EnvironmentEditorMode::Ui => {
                        inputs.ensure_input(
                            InputKey::EnvName,
                            &draft.profile.name,
                            "Environment name (e.g. Production)...",
                            false,
                            window,
                            cx,
                            Self::handle_input_event,
                        );
                        for (idx, var) in draft.profile.variables.iter().enumerate() {
                            inputs.ensure_input(
                                InputKey::EnvVarKey(idx),
                                &var.key,
                                "VARIABLE_KEY",
                                false,
                                window,
                                cx,
                                Self::handle_input_event,
                            );
                            let is_masked = var.is_secret
                                && !self.state.revealed_env_secret_rows.contains(&idx);
                            inputs.ensure_input(
                                InputKey::EnvVarValue(idx),
                                &var.value,
                                if var.is_secret {
                                    "secret value or vault:// / aws-sm:// / keepass:// URI"
                                } else {
                                    "value"
                                },
                                is_masked,
                                window,
                                cx,
                                Self::handle_input_event,
                            );
                        }
                    }
                    crate::app_state::EnvironmentEditorMode::Code => {
                        inputs.ensure_editor(
                            InputKey::EnvCode,
                            &draft.code_buffer,
                            "name = \"Production\"\n\n[variables]\nBASE_URL = \"https://api.example.com\"\n",
                            InputKey::EnvCode.editor_language().unwrap_or("toml"),
                            window,
                            cx,
                            Self::handle_editor_event,
                        );
                    }
                }
            }
        }

        if let Some(ref dlg) = self.state.wsdl_import_dialog {
            inputs.ensure_editor(
                InputKey::WsdlImportText,
                &dlg.wsdl_text,
                "<!-- Paste WSDL XML here or click Choose .wsdl File -->",
                "html",
                window,
                cx,
                Self::handle_editor_event,
            );
        }

        if let Some(ref dlg) = self.state.import_dialog {
            let placeholder = match dlg.active_tab {
                crate::app_state::ImportFormatTab::Curl => {
                    "Paste a cURL command (e.g. curl -X POST https://api.example.com ...)"
                }
                crate::app_state::ImportFormatTab::Postman => {
                    "Paste Postman Collection/Environment JSON or choose a .json file"
                }
                crate::app_state::ImportFormatTab::Bruno => {
                    "Paste Bruno JSON or .bru request, or choose a Bruno folder / file"
                }
                crate::app_state::ImportFormatTab::Auto => {
                    "Paste cURL, Postman JSON, Bruno JSON/.bru, or choose a folder/file"
                }
            };
            inputs.ensure_editor(
                InputKey::ImportText,
                &dlg.text_input,
                placeholder,
                "json",
                window,
                cx,
                Self::handle_editor_event,
            );
        }

        inputs.sync_all_template_highlights(cx);
        if self.state.is_security_vault_modal_open {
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

        if self.state.is_proxy_modal_open {
            let gproxy_port = self.state.global_proxy.port.to_string();
            let gproxy_bypass = self.state.global_proxy.bypass_list.join(", ");
            inputs.ensure_input(
                InputKey::GlobalProxyHost,
                &self.state.global_proxy.host,
                "Proxy host (e.g. 127.0.0.1)",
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
            inputs.ensure_input(
                InputKey::GlobalProxyBypass,
                &gproxy_bypass,
                "localhost, 127.0.0.1",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.is_settings_modal_open && !self.state.settings_tab_ai {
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

        if let Some(modal) = &self.state.parent_settings_modal {
            inputs.ensure_input(
                InputKey::ParentSettingTimeout,
                &modal.timeout_draft,
                "Inherit",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::ParentSettingMaxRedirects,
                &modal.max_redirects_draft,
                "Inherit",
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

        if self.state.mock.is_open {
            inputs.ensure_input(
                InputKey::MockHostPort,
                &self.state.mock.host_port,
                "127.0.0.1:18080",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftMethod,
                &self.state.mock.draft_method,
                "GET",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftPath,
                &self.state.mock.draft_path,
                "/api/users/:id",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftStatus,
                &self.state.mock.draft_status,
                "200",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftHeaderRule,
                &self.state.mock.draft_header_rule,
                "Header rule: X-Env=dev",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftQueryRule,
                &self.state.mock.draft_query_rule,
                "Query rule: role=admin",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftBodyRule,
                &self.state.mock.draft_body_rule,
                "Body rule: $.op=double or substring",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftBody,
                &self.state.mock.draft_body,
                "Response body / Template / JS script",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftDatasetPath,
                &self.state.mock.draft_dataset_path,
                "Optional user dataset path (CSV / JSON / NDJSON)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.git.is_open {
            inputs.ensure_input(
                InputKey::GitCommitMessage,
                &self.state.git.commit_message,
                "Commit message (e.g. Add auth requests)...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GitNewBranchName,
                &self.state.git.new_branch_name,
                "New branch name...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.is_load_tester_modal_open {
            inputs.ensure_input(
                InputKey::LoadIterations,
                &self.state.load_iterations_str,
                "20",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadConcurrency,
                &self.state.load_concurrency_str,
                "4",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadDelayMs,
                &self.state.load_delay_ms_str,
                "0",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadRampUpSecs,
                &self.state.load_ramp_up_str,
                "5",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadRampDownSecs,
                &self.state.load_ramp_down_str,
                "5",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadDurationSecs,
                &self.state.load_duration_str,
                "20",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadTargetRps,
                &self.state.load_target_rps_str,
                "50",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            for (idx, (vus, secs)) in self.state.load_stages.iter().enumerate() {
                inputs.ensure_input(
                    InputKey::LoadStageVus(idx),
                    vus,
                    "10",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::LoadStageDurationSecs(idx),
                    secs,
                    "15",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }
            inputs.ensure_input(
                InputKey::LoadThinkA,
                &self.state.load_think_a_str,
                "200",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadThinkB,
                &self.state.load_think_b_str,
                "600",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadBarrierGroupSize,
                &self.state.load_barrier_size_str,
                "4",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadBarrierTimeoutMs,
                &self.state.load_barrier_timeout_str,
                "5000",
                false,
                window,
                cx,
                Self::handle_input_event,
            );

            let active_flow = self.state.active_request().and_then(|r| r.flow.as_ref());
            let w_str = active_flow
                .and_then(|f| f.weight_percent)
                .map(|v| v.to_string())
                .unwrap_or_default();
            let lc_str = active_flow
                .and_then(|f| f.loop_count)
                .map(|v| v.to_string())
                .unwrap_or_default();
            let if_str = active_flow
                .and_then(|f| f.condition_if.as_deref())
                .unwrap_or("");
            let while_str = active_flow
                .and_then(|f| f.loop_while.as_deref())
                .unwrap_or("");

            inputs.ensure_input(
                InputKey::FlowWeightPercent,
                &w_str,
                "50",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::FlowLoopCount,
                &lc_str,
                "1",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::FlowConditionIf,
                if_str,
                "prev.status == 200",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::FlowLoopWhile,
                while_str,
                "res.status == 202",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadDataFilePath,
                &self.state.load_data_file_path,
                "Path to .csv or .json data file...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadProfileName,
                &self.state.load_profile_name_str,
                "Profile name...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            for (idx, entry) in self.state.load_discovered_requests.iter().enumerate() {
                let flow = entry.request.flow.as_ref();
                let wt = flow
                    .and_then(|f| f.weight_percent)
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                let lc = flow
                    .and_then(|f| f.loop_count)
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                let if_c = flow.and_then(|f| f.condition_if.as_deref()).unwrap_or("");
                let wh_c = flow.and_then(|f| f.loop_while.as_deref()).unwrap_or("");
                inputs.ensure_input(
                    InputKey::LoadReqWeight(idx),
                    &wt,
                    "Wt%",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::LoadReqLoop(idx),
                    &lc,
                    "1",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::LoadReqIf(idx),
                    if_c,
                    "If expr...",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
                inputs.ensure_input(
                    InputKey::LoadReqWhile(idx),
                    wh_c,
                    "While expr...",
                    false,
                    window,
                    cx,
                    Self::handle_input_event,
                );
            }
            inputs.ensure_input(
                InputKey::LoadMaxDurationMs,
                &self.state.load_max_duration_ms_str,
                "Max ms",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadMinSizeBytes,
                &self.state.load_min_size_bytes_str,
                "Min B",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadMaxSizeBytes,
                &self.state.load_max_size_bytes_str,
                "Max B",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadSlaP95Ms,
                &self.state.load_sla_p95_str,
                "p95 ms",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadSlaP99Ms,
                &self.state.load_sla_p99_str,
                "p99 ms",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::LoadSlaErrorPct,
                &self.state.load_sla_err_str,
                "Err %",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }
    }
}
