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

/// State for the Local Mock Server modal and draft rule editor.
#[derive(Debug, Clone)]
pub struct MockServerState {
    pub is_open: bool,
    pub config: aura_core::mock::MockServerConfigFile,
    pub server_handle: Option<aura_mock::MockServerHandle>,
    pub host_port: String,
    pub draft_method: String,
    pub draft_path: String,
    pub draft_status: String,
    pub draft_mode: aura_core::mock::MockResponseMode,
    pub draft_body: String,
    pub draft_header_rule: String,
    pub draft_query_rule: String,
    pub draft_body_rule: String,
    pub draft_dataset_path: String,
}

impl Default for MockServerState {
    fn default() -> Self {
        Self {
            is_open: false,
            config: aura_core::mock::MockServerConfigFile::default(),
            server_handle: None,
            host_port: "127.0.0.1:18080".to_string(),
            draft_method: "GET".to_string(),
            draft_path: "/api/users/:id".to_string(),
            draft_status: "200".to_string(),
            draft_mode: aura_core::mock::MockResponseMode::Template,
            draft_body: r#"{"id":"{{req.params.id}}","uuid":"{{$uuid}}","email":"{{$faker.internet.email}}"}"#.to_string(),
            draft_header_rule: String::new(),
            draft_query_rule: String::new(),
            draft_body_rule: String::new(),
            draft_dataset_path: String::new(),
        }
    }
}
