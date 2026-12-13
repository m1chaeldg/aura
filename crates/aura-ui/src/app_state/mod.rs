//! Main application state for UI coordinating Domain Stores and Services.

use crate::keybindings::KeybindingPreset;
use crate::preferences::UpdateCheckFrequency;
use crate::services::ReleaseInfo;
use crate::stores::{
    EditorTab, LayoutOrientation, ResponseBodyMode, ResponseTab, WorkspaceStore, WorkspaceTab,
};
use aura_core::model::{AuraRequest, Collection, HttpMethod};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Category tabs in the unified Application Settings dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsCategory {
    #[default]
    General,
    Keybindings,
    Proxy,
    Security,
    Ai,
    Updates,
}

impl SettingsCategory {
    pub const ALL: [Self; 6] = [
        Self::General,
        Self::Keybindings,
        Self::Proxy,
        Self::Security,
        Self::Ai,
        Self::Updates,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Keybindings => "Keybindings",
            Self::Proxy => "Proxy",
            Self::Security => "Security & Certs",
            Self::Ai => "AI & Agents",
            Self::Updates => "Updates",
        }
    }

    pub fn search_keywords(&self) -> &'static str {
        match self {
            Self::General => {
                "general workspace editor auto-save autosave default request settings ssl redirects timeout"
            }
            Self::Keybindings => "keybindings keymap preset shortcuts hotkeys vscode postman insomnia",
            Self::Proxy => {
                "proxy network firewall automatic custom http https socks5 socks5h bypass auth authentication user password"
            }
            Self::Security => {
                "security certs certificates mtls vault keychain keepass hashicorp aws secrets cache"
            }
            Self::Ai => "ai agents llm openai anthropic cli profile redact secrets system prompt",
            Self::Updates => "updates auto-update github release version check",
        }
    }
}

mod ai_actions;
mod domain_states;
mod editor_dialog;
mod environment_actions;
mod history_actions;
mod import_actions;
mod inline_input_edit;
mod inline_input_nav;
mod item_dialogs;
mod layout_and_palette;
mod load_config;
mod network_actions;
mod protocols;
mod request_editing;
mod security_actions;
mod types;
mod workspace_tabs;

#[cfg(test)]
mod tests;

pub use domain_states::*;
pub use import_actions::{
    persist_imported_bundle_to_disk, ImportDialogState, ImportDiskSummary, ImportFormatTab,
    ImportPreparedBundle,
};
pub use protocols::WsdlImportDialogState;
pub use types::*;

/// Main application state for UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuraAppState {
    pub tabs: Vec<WorkspaceTab>,
    pub active_tab_index: usize,
    pub split_ratio: f32, // 0.1 to 0.9 (default 0.5)
    pub orientation: LayoutOrientation,
    pub active_editor_tab: EditorTab,
    pub active_response_tab: ResponseTab,
    pub active_body_mode: ResponseBodyMode,
    #[serde(skip)]
    pub response_language_override: Option<crate::services::ResponseLanguage>,
    #[serde(default = "default_true")]
    pub response_soft_wrap: bool,
    #[serde(skip)]
    pub response_tree_collapsed: std::collections::HashSet<String>,
    #[serde(skip)]
    pub response_table_search: String,
    #[serde(skip)]
    pub response_table_sort_col: Option<usize>,
    #[serde(skip)]
    pub response_table_sort_asc: bool,
    #[serde(skip)]
    pub response_bi_chart_type: crate::services::ChartType,
    #[serde(skip)]
    pub response_bi_agg_op: crate::services::AggregationOp,
    #[serde(skip)]
    pub response_bi_x_col: Option<String>,
    #[serde(skip)]
    pub response_bi_y_col: Option<String>,
    #[serde(skip)]
    pub response_bi_pivot_col: Option<String>,
    pub is_code_mode: bool, // Dual-mode: Visual vs Code Editor (TOML)
    pub is_command_palette_open: bool,
    #[serde(skip)]
    pub is_method_dropdown_open: bool,
    #[serde(skip)]
    pub is_protocol_dropdown_open: bool,
    #[serde(skip)]
    pub is_body_format_dropdown_open: bool,
    #[serde(skip)]
    pub is_response_lang_dropdown_open: bool,
    #[serde(skip)]
    pub is_env_dropdown_open: bool,
    #[serde(skip)]
    pub graphql_schemas: std::collections::HashMap<String, aura_core::graphql::GraphQLSchema>,
    #[serde(skip)]
    pub is_graphql_introspecting: bool,
    #[serde(skip)]
    pub show_graphql_schema: bool,
    #[serde(skip)]
    pub grpc_schemas: std::collections::HashMap<String, aura_core::grpc::ProtoSchema>,
    #[serde(skip)]
    pub ws_senders: std::collections::HashMap<
        String,
        tokio::sync::mpsc::UnboundedSender<aura_engine::WsCommand>,
    >,
    #[serde(skip)]
    pub ws_composer_text: String,
    #[serde(skip)]
    pub ws_template_name: String,
    #[serde(skip)]
    pub soap_operation: String,
    #[serde(skip)]
    pub soap_namespace: String,
    #[serde(skip)]
    pub soap_action: String,
    #[serde(skip)]
    pub wsdl_import_dialog: Option<WsdlImportDialogState>,
    #[serde(skip)]
    pub import_dialog: Option<ImportDialogState>,
    pub is_log_viewer_open: bool,
    #[serde(default)]
    pub is_log_viewer_text_mode: bool,
    #[serde(default)]
    pub is_sidebar_collapsed: bool,
    pub log_filter_level: Option<aura_engine::LogLevel>,
    pub log_filter_subsystem: Option<String>,
    pub log_search: String,
    pub command_palette_search: String,
    pub selected_palette_index: usize,
    pub collections: Vec<Collection>,
    #[serde(skip)]
    pub environments: Vec<(PathBuf, aura_core::model::EnvironmentProfile)>,
    #[serde(default)]
    pub active_environment_id: Option<String>,
    #[serde(skip)]
    pub clipboard_environment: Option<aura_core::model::EnvironmentProfile>,
    #[serde(skip)]
    pub environment_editor: Option<EnvironmentEditorState>,
    pub is_dragging_divider: bool,
    pub keybinding_preset: KeybindingPreset,
    pub status_message: Option<String>,
    pub workspace_store: WorkspaceStore,
    #[serde(skip)]
    pub history_store: crate::stores::HistoryStore,
    #[serde(skip)]
    pub sidebar_mode: SidebarMode,
    pub inline_rename: Option<InlineRenameState>,
    pub rename_dialog: Option<RenameDialogState>,
    pub move_to_dialog: Option<MoveToDialogState>,
    pub drag_target: Option<PathBuf>,
    pub pending_delete_path: Option<PathBuf>,
    pub editor_dialog: Option<EditorDialogState>,
    pub active_input_target: Option<ActiveInputTarget>,
    pub active_script_sub_tab: ScriptSubTab,
    #[serde(skip)]
    pub show_script_reference: bool,
    #[serde(skip)]
    pub reference_category: Option<String>,
    #[serde(skip)]
    pub setting_timeout_draft: Option<String>,
    #[serde(skip)]
    pub setting_timeout_error: Option<String>,
    #[serde(skip)]
    pub setting_max_redirects_draft: Option<String>,
    #[serde(skip)]
    pub setting_max_redirects_error: Option<String>,
    #[serde(default = "default_auto_save_enabled")]
    pub auto_save_enabled: bool,
    #[serde(default = "default_auto_save_delay_ms")]
    pub auto_save_delay_ms: u64,
    #[serde(default)]
    pub domain_client_certs: Vec<aura_core::model::ClientCertificateConfig>,
    #[serde(default)]
    pub vault_config: aura_engine::VaultConfig,
    #[serde(default)]
    pub global_proxy: aura_core::model::ProxyConfig,
    #[serde(default)]
    pub cookie_jar: aura_core::cookies::CookieJar,
    #[serde(skip)]
    pub interceptor_manager: aura_core::interceptor::InterceptorManager,
    #[serde(skip)]
    pub capture_proxy_handle: Option<aura_engine::CaptureProxyHandle>,
    #[serde(skip)]
    pub is_oauth2_in_flight: bool,
    #[serde(skip)]
    pub is_file_dialog_open: bool,
    #[serde(skip)]
    pub is_security_vault_modal_open: bool,
    #[serde(skip)]
    pub is_cookie_modal_open: bool,
    #[serde(skip)]
    pub open_top_menu: Option<TopMenuKind>,
    #[serde(skip)]
    pub active_tab_context_menu: Option<TabContextMenuState>,
    #[serde(skip)]
    pub is_settings_modal_open: bool,
    #[serde(skip)]
    pub is_about_modal_open: bool,
    #[serde(skip)]
    pub is_help_modal_open: bool,
    #[serde(skip)]
    pub is_update_modal_open: bool,
    #[serde(default)]
    pub update_check_frequency: UpdateCheckFrequency,
    #[serde(default)]
    pub include_prereleases: bool,
    #[serde(default)]
    pub last_update_check_epoch: Option<i64>,
    #[serde(skip)]
    pub update_checking: bool,
    #[serde(skip)]
    pub update_installing: bool,
    #[serde(skip)]
    pub update_available: Option<ReleaseInfo>,
    #[serde(skip)]
    pub update_status_message: Option<String>,
    #[serde(default)]
    pub ai_prefs: crate::preferences::AiPreferences,
    #[serde(default)]
    pub global_request_settings: aura_core::model::GlobalRequestSettings,
    #[serde(skip)]
    pub global_timeout_draft: Option<String>,
    #[serde(skip)]
    pub global_timeout_error: Option<String>,
    #[serde(skip)]
    pub global_max_redirects_draft: Option<String>,
    #[serde(skip)]
    pub global_max_redirects_error: Option<String>,
    #[serde(skip)]
    pub is_ai_drawer_open: bool,
    #[serde(skip)]
    pub ai_chat_history: Vec<crate::services::AiChatMessage>,
    #[serde(skip)]
    pub ai_prompt_draft: String,
    #[serde(skip)]
    pub ai_is_busy: bool,
    #[serde(skip)]
    pub ai_status_message: Option<String>,
    #[serde(skip)]
    pub ai_discovery_in_flight: bool,
    #[serde(skip)]
    pub ai_cancel_token: Option<tokio_util::sync::CancellationToken>,
    #[serde(skip)]
    pub ai_custom_cli_name: String,
    #[serde(skip)]
    pub ai_custom_cli_cmd: String,
    #[serde(skip)]
    pub ai_custom_cli_args: String,
    #[serde(skip)]
    pub ai_http_name: String,
    #[serde(skip)]
    pub ai_http_url: String,
    #[serde(skip)]
    pub ai_http_model: String,
    #[serde(skip)]
    pub ai_http_api_key: String,
    #[serde(skip)]
    pub settings_category: SettingsCategory,
    #[serde(skip)]
    pub settings_search_query: String,
    #[serde(skip)]
    pub proxy_http_url_error: Option<String>,
    #[serde(skip)]
    pub proxy_https_url_error: Option<String>,
    #[serde(skip)]
    pub proxy_port_error: Option<String>,
    #[serde(skip)]
    pub proxy_per_protocol: bool,
    #[serde(skip)]
    pub detected_system_proxy: Option<aura_engine::proxy::DetectedSystemProxy>,
    #[serde(skip)]
    pub cookie_domain_filter: String,
    #[serde(skip)]
    pub draft_cookie_domain: String,
    #[serde(skip)]
    pub draft_cookie_path: String,
    #[serde(skip)]
    pub draft_cookie_name: String,
    #[serde(skip)]
    pub draft_cookie_value: String,
    #[serde(skip)]
    pub draft_cookie_secure: bool,
    #[serde(skip)]
    pub is_proxy_modal_open: bool,
    #[serde(skip)]
    pub is_interceptor_modal_open: bool,
    #[serde(skip)]
    pub mock: MockServerState,
    #[serde(skip)]
    pub interceptor_bind_addr: String,
    #[serde(skip)]
    pub draft_rule_match: String,
    #[serde(skip)]
    pub draft_rule_target: String,
    #[serde(skip)]
    pub is_codegen_modal_open: bool,
    #[serde(skip, default = "default_codegen_language")]
    pub codegen_language: aura_core::codegen::CodegenLanguage,
    #[serde(skip)]
    pub codegen_resolve_vars: bool,
    #[serde(skip)]
    pub keychain_service: String,
    #[serde(skip)]
    pub keychain_key: String,
    #[serde(skip)]
    pub keychain_value: String,
    #[serde(skip)]
    pub draft_vault_profile_name: String,
    #[serde(skip)]
    pub draft_aws_profile_name: String,
    #[serde(skip)]
    pub draft_keepass_name: String,
    #[serde(skip)]
    pub draft_keepass_db_path: String,
    #[serde(skip)]
    pub draft_keepass_keyfile_path: String,
    #[serde(skip)]
    pub draft_keepass_password: String,
    #[serde(skip)]
    pub revealed_env_secret_rows: std::collections::HashSet<usize>,
    #[serde(skip)]
    pub draft_cert_domain: String,
    #[serde(skip)]
    pub draft_cert_path: String,
    #[serde(skip)]
    pub draft_cert_key_path: String,
    #[serde(skip)]
    pub draft_cert_passphrase: String,
    #[serde(skip)]
    pub git: GitModalState,
    #[serde(skip)]
    pub is_load_tester_modal_open: bool,
    #[serde(skip)]
    pub load_profile_mode: aura_engine::LoadProfileMode,
    #[serde(skip)]
    pub load_use_collection: bool,
    #[serde(skip)]
    pub load_iterations_str: String,
    #[serde(skip)]
    pub load_concurrency_str: String,
    #[serde(skip)]
    pub load_delay_ms_str: String,
    #[serde(skip)]
    pub load_ramp_up_str: String,
    #[serde(skip)]
    pub load_ramp_down_str: String,
    #[serde(skip)]
    pub load_duration_str: String,
    #[serde(skip)]
    pub load_target_rps_enabled: bool,
    #[serde(skip)]
    pub load_target_rps_str: String,
    #[serde(skip)]
    pub load_stages: Vec<(String, String)>,
    #[serde(skip)]
    pub load_is_running: bool,
    #[serde(skip)]
    pub load_cancel: Option<tokio_util::sync::CancellationToken>,
    #[serde(skip)]
    pub load_live_records: Vec<aura_engine::RunnerExecutionRecord>,
    #[serde(skip)]
    pub load_report: Option<aura_engine::RunnerReport>,
    #[serde(skip)]
    pub load_error: Option<String>,
    #[serde(skip)]
    pub load_think_mode: LoadThinkMode,
    #[serde(skip)]
    pub load_think_a_str: String,
    #[serde(skip)]
    pub load_think_b_str: String,
    #[serde(skip)]
    pub load_barrier_enabled: bool,
    #[serde(skip)]
    pub load_barrier_size_str: String,
    #[serde(skip)]
    pub load_barrier_timeout_str: String,
    #[serde(skip)]
    pub load_weighted_routing: bool,
    #[serde(skip)]
    pub load_data_enabled: bool,
    #[serde(skip)]
    pub load_data_file_path: String,
    #[serde(skip)]
    pub load_data_sharing: aura_engine::DataSharingMode,
    #[serde(skip)]
    pub load_data_eof: aura_engine::DataEofBehavior,
    #[serde(skip)]
    pub load_max_duration_ms_str: String,
    #[serde(skip)]
    pub load_min_size_bytes_str: String,
    #[serde(skip)]
    pub load_max_size_bytes_str: String,
    #[serde(skip)]
    pub load_sla_p95_str: String,
    #[serde(skip)]
    pub load_sla_p99_str: String,
    #[serde(skip)]
    pub load_sla_err_str: String,
    #[serde(skip)]
    pub load_results_tab: LoadResultsViewTab,
    #[serde(skip)]
    pub load_chart_metric: LoadChartMetric,
    #[serde(skip)]
    pub load_modal_tab: LoadModalTab,
    #[serde(skip)]
    pub load_target_scope: aura_sync::LoadTargetScope,
    #[serde(skip)]
    pub load_env_override: Option<String>,
    #[serde(skip)]
    pub load_profile_name_str: String,
    #[serde(skip)]
    pub load_saved_profiles: Vec<aura_sync::WorkspaceLoadProfile>,
    #[serde(skip)]
    pub load_discovered_requests: Vec<LoadRequestEntry>,
    #[serde(skip)]
    pub load_request_overrides:
        std::collections::HashMap<String, aura_sync::LoadProfileRequestOverride>,
    #[serde(skip)]
    pub load_scope_dropdown_open: bool,
    #[serde(skip)]
    pub load_env_dropdown_open: bool,
    #[serde(skip)]
    pub load_profile_dropdown_open: bool,
    #[serde(skip, default = "default_workspace_service")]
    pub workspace_service: std::sync::Arc<crate::services::WorkspaceService>,
    #[serde(skip, default = "default_execution_service")]
    pub execution_service: std::sync::Arc<crate::services::ExecutionService>,
}

fn default_true() -> bool {
    true
}

fn default_auto_save_enabled() -> bool {
    true
}

fn default_auto_save_delay_ms() -> u64 {
    1000
}

fn default_workspace_service() -> std::sync::Arc<crate::services::WorkspaceService> {
    std::sync::Arc::new(crate::services::WorkspaceService::new())
}

fn default_execution_service() -> std::sync::Arc<crate::services::ExecutionService> {
    std::sync::Arc::new(crate::services::ExecutionService::new())
}

fn default_codegen_language() -> aura_core::codegen::CodegenLanguage {
    aura_core::codegen::CodegenLanguage::Curl
}

impl Default for AuraAppState {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab_index: 0,
            split_ratio: 0.5,
            orientation: LayoutOrientation::Horizontal,
            active_editor_tab: EditorTab::Params,
            active_response_tab: ResponseTab::Body,
            active_body_mode: ResponseBodyMode::Pretty,
            response_language_override: None,
            response_soft_wrap: true,
            response_tree_collapsed: std::collections::HashSet::new(),
            response_table_search: String::new(),
            response_table_sort_col: None,
            response_table_sort_asc: true,
            response_bi_chart_type: crate::services::ChartType::Bar,
            response_bi_agg_op: crate::services::AggregationOp::Count,
            response_bi_x_col: None,
            response_bi_y_col: None,
            response_bi_pivot_col: None,
            is_code_mode: false,
            is_command_palette_open: false,
            is_method_dropdown_open: false,
            is_protocol_dropdown_open: false,
            is_body_format_dropdown_open: false,
            is_response_lang_dropdown_open: false,
            is_env_dropdown_open: false,
            graphql_schemas: std::collections::HashMap::new(),
            is_graphql_introspecting: false,
            show_graphql_schema: true,
            grpc_schemas: std::collections::HashMap::new(),
            ws_senders: std::collections::HashMap::new(),
            ws_composer_text: String::new(),
            ws_template_name: String::new(),
            soap_operation: "Operation".to_string(),
            soap_namespace: "http://tempuri.org/".to_string(),
            soap_action: String::new(),
            wsdl_import_dialog: None,
            import_dialog: None,
            is_log_viewer_open: false,
            is_log_viewer_text_mode: false,
            is_sidebar_collapsed: false,
            log_filter_level: None,
            log_filter_subsystem: None,
            log_search: String::new(),
            command_palette_search: String::new(),
            selected_palette_index: 0,
            collections: Vec::new(),
            environments: Vec::new(),
            active_environment_id: None,
            clipboard_environment: None,
            environment_editor: None,
            is_dragging_divider: false,
            keybinding_preset: KeybindingPreset::VsCode,
            status_message: None,
            workspace_store: WorkspaceStore::new(),
            inline_rename: None,
            rename_dialog: None,
            move_to_dialog: None,
            drag_target: None,
            pending_delete_path: None,
            editor_dialog: None,
            active_input_target: None,
            active_script_sub_tab: ScriptSubTab::PreRequest,
            show_script_reference: false,
            reference_category: None,
            setting_timeout_draft: None,
            setting_timeout_error: None,
            setting_max_redirects_draft: None,
            setting_max_redirects_error: None,
            auto_save_enabled: true,
            auto_save_delay_ms: 1000,
            domain_client_certs: Vec::new(),
            vault_config: aura_engine::VaultConfig::default(),
            global_proxy: aura_core::model::ProxyConfig::default(),
            cookie_jar: aura_core::cookies::CookieJar::default(),
            interceptor_manager: aura_core::interceptor::InterceptorManager::default(),
            capture_proxy_handle: None,
            is_oauth2_in_flight: false,
            is_file_dialog_open: false,
            is_security_vault_modal_open: false,
            is_cookie_modal_open: false,
            open_top_menu: None,
            active_tab_context_menu: None,
            is_settings_modal_open: false,
            is_about_modal_open: false,
            is_help_modal_open: false,
            is_update_modal_open: false,
            update_check_frequency: UpdateCheckFrequency::default(),
            include_prereleases: false,
            last_update_check_epoch: None,
            update_checking: false,
            update_installing: false,
            update_available: None,
            update_status_message: None,
            ai_prefs: crate::preferences::AiPreferences::default(),
            global_request_settings: aura_core::model::GlobalRequestSettings::default(),
            global_timeout_draft: None,
            global_timeout_error: None,
            global_max_redirects_draft: None,
            global_max_redirects_error: None,
            is_ai_drawer_open: false,
            ai_chat_history: Vec::new(),
            ai_prompt_draft: String::new(),
            ai_is_busy: false,
            ai_status_message: None,
            ai_discovery_in_flight: false,
            ai_cancel_token: None,
            ai_custom_cli_name: String::new(),
            ai_custom_cli_cmd: String::new(),
            ai_custom_cli_args: "-p {prompt}".to_string(),
            ai_http_name: String::new(),
            ai_http_url: "https://api.openai.com/v1".to_string(),
            ai_http_model: "gpt-4o".to_string(),
            ai_http_api_key: "$OPENAI_API_KEY".to_string(),
            settings_category: SettingsCategory::General,
            settings_search_query: String::new(),
            history_store: crate::stores::HistoryStore::new(),
            sidebar_mode: SidebarMode::Collections,
            proxy_http_url_error: None,
            proxy_https_url_error: None,
            proxy_port_error: None,
            proxy_per_protocol: false,
            detected_system_proxy: None,
            cookie_domain_filter: String::new(),
            draft_cookie_domain: String::new(),
            draft_cookie_path: "/".to_string(),
            draft_cookie_name: String::new(),
            draft_cookie_value: String::new(),
            draft_cookie_secure: false,
            is_proxy_modal_open: false,
            is_interceptor_modal_open: false,
            mock: MockServerState::default(),
            interceptor_bind_addr: "127.0.0.1:8888".to_string(),
            draft_rule_match: String::new(),
            draft_rule_target: String::new(),
            is_codegen_modal_open: false,
            codegen_language: default_codegen_language(),
            codegen_resolve_vars: true,
            keychain_service: "aura".to_string(),
            keychain_key: String::new(),
            keychain_value: String::new(),
            draft_vault_profile_name: String::new(),
            draft_aws_profile_name: String::new(),
            draft_keepass_name: String::new(),
            draft_keepass_db_path: String::new(),
            draft_keepass_keyfile_path: String::new(),
            draft_keepass_password: String::new(),
            revealed_env_secret_rows: std::collections::HashSet::new(),
            draft_cert_domain: String::new(),
            draft_cert_path: String::new(),
            draft_cert_key_path: String::new(),
            draft_cert_passphrase: String::new(),
            git: GitModalState::default(),
            is_load_tester_modal_open: false,
            load_profile_mode: aura_engine::LoadProfileMode::FixedIterations,
            load_use_collection: false,
            load_iterations_str: "20".to_string(),
            load_concurrency_str: "4".to_string(),
            load_delay_ms_str: "0".to_string(),
            load_ramp_up_str: "5".to_string(),
            load_ramp_down_str: "5".to_string(),
            load_duration_str: "20".to_string(),
            load_target_rps_enabled: false,
            load_target_rps_str: "50".to_string(),
            load_stages: vec![
                ("5".to_string(), "5".to_string()),
                ("25".to_string(), "10".to_string()),
                ("5".to_string(), "5".to_string()),
            ],
            load_is_running: false,
            load_cancel: None,
            load_live_records: Vec::new(),
            load_report: None,
            load_error: None,
            load_think_mode: LoadThinkMode::None,
            load_think_a_str: "200".to_string(),
            load_think_b_str: "600".to_string(),
            load_barrier_enabled: false,
            load_barrier_size_str: "4".to_string(),
            load_barrier_timeout_str: "5000".to_string(),
            load_weighted_routing: false,
            load_data_enabled: false,
            load_data_file_path: String::new(),
            load_data_sharing: aura_engine::DataSharingMode::AllVUs,
            load_data_eof: aura_engine::DataEofBehavior::Recycle,
            load_max_duration_ms_str: String::new(),
            load_min_size_bytes_str: String::new(),
            load_max_size_bytes_str: String::new(),
            load_sla_p95_str: String::new(),
            load_sla_p99_str: String::new(),
            load_sla_err_str: String::new(),
            load_results_tab: LoadResultsViewTab::TimeSeriesCharts,
            load_chart_metric: LoadChartMetric::Rps,
            load_modal_tab: LoadModalTab::SetupAndScope,
            load_target_scope: aura_sync::LoadTargetScope::ActiveRequest,
            load_env_override: None,
            load_profile_name_str: "Default Profile".to_string(),
            load_saved_profiles: Vec::new(),
            load_discovered_requests: Vec::new(),
            load_request_overrides: std::collections::HashMap::new(),
            load_scope_dropdown_open: false,
            load_env_dropdown_open: false,
            load_profile_dropdown_open: false,
            workspace_service: default_workspace_service(),
            execution_service: default_execution_service(),
        }
    }
}

impl AuraAppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn git_workspace_dir(&self) -> PathBuf {
        self.workspace_store
            .workspace_root
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    }

    pub fn set_editor_tab(&mut self, tab: EditorTab) {
        self.active_editor_tab = tab;
        if tab == EditorTab::Spec {
            if let Some(active_tab) = self.tabs.get_mut(self.active_tab_index) {
                active_tab.sync_spec_from_request();
            }
        }
    }

    pub fn active_tab(&self) -> Option<&WorkspaceTab> {
        self.tabs.get(self.active_tab_index)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut WorkspaceTab> {
        self.tabs.get_mut(self.active_tab_index)
    }

    pub fn active_request(&self) -> Option<&AuraRequest> {
        self.active_tab().map(|t| &t.request)
    }

    pub fn active_request_mut(&mut self) -> Option<&mut AuraRequest> {
        self.active_tab_mut().map(|t| &mut t.request)
    }

    pub fn set_active_url(&mut self, url: String) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            tab.request.url = url;
            tab.mark_dirty(true);
            tab.sync_spec_from_request();
        }
    }

    pub fn set_active_editor_tab(&mut self, tab: EditorTab) {
        self.set_editor_tab(tab);
    }

    pub fn set_response_tab(&mut self, tab: ResponseTab) {
        self.active_response_tab = tab;
    }

    pub fn set_response_body_mode(&mut self, mode: ResponseBodyMode) {
        self.active_body_mode = mode;
    }

    pub fn toggle_response_body_mode(&mut self) {
        self.active_body_mode = match self.active_body_mode {
            ResponseBodyMode::Pretty => ResponseBodyMode::Compress,
            ResponseBodyMode::Compress => ResponseBodyMode::Raw,
            ResponseBodyMode::Raw => ResponseBodyMode::Pretty,
        };
    }

    pub fn cycle_response_language(
        &mut self,
        current_effective: crate::services::ResponseLanguage,
    ) {
        self.response_language_override = Some(current_effective.next());
    }

    pub fn toggle_response_soft_wrap(&mut self) {
        self.response_soft_wrap = !self.response_soft_wrap;
    }

    pub fn toggle_response_tree_node(&mut self, id: &str) {
        if !self.response_tree_collapsed.remove(id) {
            self.response_tree_collapsed.insert(id.to_string());
        }
    }

    pub fn expand_all_response_tree(&mut self) {
        self.response_tree_collapsed.clear();
    }

    pub fn set_response_table_search(&mut self, query: String) {
        self.response_table_search = query;
    }

    pub fn toggle_response_table_sort(&mut self, col: usize) {
        if self.response_table_sort_col == Some(col) {
            self.response_table_sort_asc = !self.response_table_sort_asc;
        } else {
            self.response_table_sort_col = Some(col);
            self.response_table_sort_asc = true;
        }
    }

    pub fn set_response_bi_chart_type(&mut self, chart_type: crate::services::ChartType) {
        self.response_bi_chart_type = chart_type;
    }

    pub fn cycle_response_bi_agg_op(&mut self) {
        self.response_bi_agg_op = self.response_bi_agg_op.next();
    }

    fn cycle_bi_column(
        current: &Option<String>,
        columns: &[String],
        default_idx: usize,
    ) -> Option<String> {
        if columns.is_empty() {
            return None;
        }
        match current {
            Some(cur) => match columns.iter().position(|c| c == cur) {
                Some(idx) => Some(columns[(idx + 1) % columns.len()].clone()),
                None => columns.first().cloned(),
            },
            None => columns
                .get(default_idx)
                .or_else(|| columns.first())
                .cloned(),
        }
    }

    pub fn cycle_response_bi_x_col(&mut self, columns: &[String]) {
        if let Some(next) = Self::cycle_bi_column(&self.response_bi_x_col, columns, 0) {
            self.response_bi_x_col = Some(next);
        }
    }

    pub fn cycle_response_bi_y_col(&mut self, numeric_columns: &[String]) {
        self.response_bi_y_col = Self::cycle_bi_column(&self.response_bi_y_col, numeric_columns, 0);
    }

    pub fn cycle_response_bi_pivot_col(&mut self, columns: &[String]) {
        if let Some(next) = Self::cycle_bi_column(&self.response_bi_pivot_col, columns, 1) {
            self.response_bi_pivot_col = Some(next);
        }
    }

    pub fn cancel_active_request(&self) {
        self.execution_service.cancel();
    }

    pub fn cycle_method(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            tab.method = match tab.method {
                HttpMethod::GET => HttpMethod::POST,
                HttpMethod::POST => HttpMethod::PUT,
                HttpMethod::PUT => HttpMethod::PATCH,
                HttpMethod::PATCH => HttpMethod::DELETE,
                HttpMethod::DELETE => HttpMethod::GET,
                _ => HttpMethod::GET,
            };
            tab.request.method = tab.method;
            tab.mark_dirty(true);
        }
    }

    pub fn set_active_method(&mut self, method: HttpMethod) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            if tab.method != method {
                tab.method = method;
                tab.request.method = method;
                tab.mark_dirty(true);
            }
        }
        self.is_method_dropdown_open = false;
    }

    pub fn toggle_method_dropdown(&mut self) {
        self.is_method_dropdown_open = !self.is_method_dropdown_open;
    }

    pub fn close_method_dropdown(&mut self) {
        self.is_method_dropdown_open = false;
    }

    pub fn toggle_body_format_dropdown(&mut self) {
        self.is_body_format_dropdown_open = !self.is_body_format_dropdown_open;
    }

    pub fn close_body_format_dropdown(&mut self) {
        self.is_body_format_dropdown_open = false;
    }

    pub fn toggle_response_lang_dropdown(&mut self) {
        self.is_response_lang_dropdown_open = !self.is_response_lang_dropdown_open;
    }

    pub fn close_response_lang_dropdown(&mut self) {
        self.is_response_lang_dropdown_open = false;
    }

    pub fn set_response_language(&mut self, lang: crate::services::ResponseLanguage) {
        self.response_language_override = Some(lang);
        self.is_response_lang_dropdown_open = false;
    }

    pub fn toggle_env_dropdown(&mut self) {
        self.is_env_dropdown_open = !self.is_env_dropdown_open;
    }

    pub fn close_env_dropdown(&mut self) {
        self.is_env_dropdown_open = false;
    }

    pub fn active_template_context(&self) -> aura_core::templating::TemplateContext {
        let mut context = aura_core::templating::TemplateContext::default();
        if let Some(tab) = self.active_tab() {
            context.request_vars = tab.request.variables.clone();
            for (raw_key, value, enabled) in &tab.variable_rows {
                let key = raw_key.trim();
                if key.is_empty() {
                    continue;
                }
                if *enabled {
                    context.request_vars.insert(key.to_string(), value.clone());
                } else {
                    context.request_vars.remove(key);
                }
            }
            let scope_path = tab
                .scope_dir()
                .map(|p| p.as_path())
                .or(tab.file_path.as_deref());
            for (_, scope) in self.ancestor_scopes_for_tab_or_path(scope_path) {
                for (k, v) in &scope.variables {
                    if !scope.disabled_variables.contains_key(k) {
                        context.collection_vars.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        context.environment_vars = self.active_environment_vars();
        for collection in &self.collections {
            for (k, v) in &collection.variables {
                context
                    .collection_vars
                    .entry(k.clone())
                    .or_insert_with(|| v.clone());
            }
        }
        context
    }

    // =========================================================================
    // Active Inline Input & Navigation Operations
    // =========================================================================

    pub fn set_script_sub_tab(&mut self, tab: ScriptSubTab) {
        self.active_script_sub_tab = tab;
    }

    pub fn toggle_script_reference(&mut self) {
        self.show_script_reference = !self.show_script_reference;
    }

    pub fn set_active_input(&mut self, target: Option<ActiveInputTarget>) {
        self.active_input_target = target;
    }

    pub fn blur_active_input(&mut self) {
        self.active_input_target = None;
    }

    /// Acquires the single-instance lock for opening a native file/folder dialog.
    /// Returns `false` if a dialog is already open.
    pub fn try_acquire_file_dialog(&mut self) -> bool {
        if self.is_file_dialog_open {
            return false;
        }
        self.is_file_dialog_open = true;
        true
    }

    /// Releases the single-instance file/folder dialog lock.
    pub fn release_file_dialog(&mut self) {
        self.is_file_dialog_open = false;
    }
}
