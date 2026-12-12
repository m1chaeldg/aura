//! Focused domain sub-states extracted from `AuraAppState`.

/// State for the Git Sync & Commit modal.
#[derive(Debug, Clone, Default)]
pub struct GitModalState {
    pub is_open: bool,
    pub snapshot: Option<aura_sync::GitStatusSnapshot>,
    pub selected_file: Option<(String, bool)>,
    pub selected_diff: String,
    pub commit_message: String,
    pub new_branch_name: String,
    pub is_busy: bool,
    pub last_output: Option<String>,
    pub error: Option<String>,
}

/// View mode for the right-pane Mock Server rule & config editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MockEditorMode {
    #[default]
    Visual,
    Code,
    Split,
}

impl MockEditorMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Visual => "Visual",
            Self::Code => "Code (.toml)",
            Self::Split => "Split",
        }
    }
}

/// State for the Local & Production Mock Server workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MockDropdownKind {
    Samples,
    Methods,
    PathType,
    Combinator,
    ResponseMode,
    ConditionTarget(usize),
    ConditionOperator(usize),
}

/// Built-in mock server examples available in the `Samples` dropdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MockSampleKind {
    Template,
    Faker,
    DatasetCrud,
    DatasetCsv,
    ScriptLogic,
    BinaryFile,
    PostmanEcho,
    StandardEcho,
    AllExamples,
}

#[derive(Debug, Clone)]
pub struct MockServerState {
    pub config: aura_core::mock::MockServerConfigFile,
    pub server_handle: Option<aura_mock::MockServerHandle>,
    pub host_port: String,
    pub passthrough_url: String,
    pub active_profile: String,
    pub available_profiles: Vec<String>,
    pub new_profile_name: String,
    pub selected_rule_idx: Option<usize>,
    pub selected_hit_idx: Option<usize>,
    pub editor_mode: MockEditorMode,
    pub toml_text: String,
    pub toml_error: Option<String>,
    pub search_query: String,
    // Selected rule draft fields (synced with config.routes[selected_rule_idx])
    pub rule_name: String,
    pub rule_methods: String,
    pub rule_path: String,
    pub rule_status: String,
    pub rule_delay_ms: String,
    pub rule_body: String,
    pub rule_file_path: String,
    pub rule_dataset_name: String,
    pub rule_dataset_id_field: String,
    pub rule_header_key: String,
    pub rule_header_val: String,
    pub draft_dataset_path: String,
    pub open_dropdown: Option<MockDropdownKind>,
    pub show_reference: bool,
    pub reference_category: Option<String>,
    pub dataset_preview_cache: std::collections::HashMap<String, (String, aura_mock::DatasetPreview)>,
}

impl Default for MockServerState {
    fn default() -> Self {
        let config = aura_core::mock::MockServerConfigFile::default();
        let toml_text = config.to_toml_pretty().unwrap_or_default();
        Self {
            config,
            server_handle: None,
            host_port: "127.0.0.1:18080".to_string(),
            passthrough_url: "https://postman-echo.com".to_string(),
            active_profile: "default".to_string(),
            available_profiles: vec!["default".to_string()],
            new_profile_name: String::new(),
            selected_rule_idx: None,
            selected_hit_idx: None,
            editor_mode: MockEditorMode::Visual,
            toml_text,
            toml_error: None,
            search_query: String::new(),
            rule_name: String::new(),
            rule_methods: "GET".to_string(),
            rule_path: "/api/users/:id".to_string(),
            rule_status: "200".to_string(),
            rule_delay_ms: String::new(),
            rule_body: String::new(),
            rule_file_path: String::new(),
            rule_dataset_name: String::new(),
            rule_dataset_id_field: "id".to_string(),
            rule_header_key: String::new(),
            rule_header_val: String::new(),
            draft_dataset_path: String::new(),
            open_dropdown: None,
            show_reference: false,
            reference_category: None,
            dataset_preview_cache: std::collections::HashMap::new(),
        }
    }
}
