mod modal_inputs;
mod tab_inputs;

use super::AuraWorkspaceView;
use crate::app_state::{AuraAppState, EditorDialogState};
use crate::input_registry::{InputKey, InputRegistry};
use crate::views::SidebarView;
use gpui::*;
use std::rc::Rc;

pub(super) fn ensure_inputs<'a, S: AsRef<str>>(
    inputs: &mut InputRegistry,
    specs: impl IntoIterator<Item = (InputKey, S, &'a str, bool)>,
    window: &mut Window,
    cx: &mut Context<AuraWorkspaceView>,
) {
    for (key, val, placeholder, masked) in specs {
        inputs.ensure_input(
            key,
            val.as_ref(),
            placeholder,
            masked,
            window,
            cx,
            AuraWorkspaceView::handle_input_event,
        );
    }
}

impl AuraWorkspaceView {
    pub(super) fn sync_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut inputs = std::mem::take(&mut self.inputs);
        inputs.set_template_context(self.state.active_template_context());

        self.sync_global_and_dialog_inputs(&mut inputs, window, cx);
        self.sync_active_tab_inputs(&mut inputs, window, cx);
        self.sync_modal_inputs(&mut inputs, window, cx);

        self.inputs = inputs;
        self.sync_sidebar_tree(cx);
    }

    fn sync_global_and_dialog_inputs(
        &self,
        inputs: &mut InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let url_val = self
            .state
            .tabs
            .get(self.state.active_tab_index)
            .map(|t| t.request.url.as_str())
            .unwrap_or("");
        ensure_inputs(
            inputs,
            [
                (
                    InputKey::Url,
                    url_val,
                    "Enter request URL (e.g. https://postman-echo.com/get)...",
                    false,
                ),
                (
                    InputKey::CommandPaletteSearch,
                    &self.state.command_palette_search,
                    "Search requests or type command... (Esc to dismiss)",
                    false,
                ),
            ],
            window,
            cx,
        );

        if self.state.sidebar_mode == crate::app_state::SidebarMode::History {
            inputs.ensure_input(
                InputKey::HistorySearch,
                &self.state.history_store.search_query,
                "Filter history (URL, method, status)...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.is_ai_drawer_open {
            ensure_inputs(
                inputs,
                [(
                    InputKey::AiPromptInput,
                    &self.state.ai_prompt_draft,
                    "Ask Aura AI to edit body, scripts, spec, or run commands...",
                    false,
                )],
                window,
                cx,
            );
        }

        let settings_searching = self.state.is_settings_modal_open
            && !self.state.settings_search_query.trim().is_empty();
        if self.state.is_settings_modal_open {
            inputs.ensure_input(
                InputKey::SettingsSearch,
                &self.state.settings_search_query,
                "Search settings...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        if self.state.is_settings_modal_open
            && (self.state.settings_category == crate::app_state::SettingsCategory::Ai
                || settings_searching)
        {
            ensure_inputs(
                inputs,
                [
                    (
                        InputKey::AiCustomCliName,
                        &self.state.ai_custom_cli_name,
                        "Display name (e.g. My Agent)",
                        false,
                    ),
                    (
                        InputKey::AiCustomCliCmd,
                        &self.state.ai_custom_cli_cmd,
                        "Command or path (e.g. claude)",
                        false,
                    ),
                    (
                        InputKey::AiCustomCliArgs,
                        &self.state.ai_custom_cli_args,
                        "Args template (e.g. -p {prompt})",
                        false,
                    ),
                    (
                        InputKey::AiHttpName,
                        &self.state.ai_http_name,
                        "Endpoint name (e.g. OpenRouter)",
                        false,
                    ),
                    (
                        InputKey::AiHttpUrl,
                        &self.state.ai_http_url,
                        "Base URL (e.g. https://api.openai.com/v1)",
                        false,
                    ),
                    (
                        InputKey::AiHttpModel,
                        &self.state.ai_http_model,
                        "Model (e.g. gpt-4o)",
                        false,
                    ),
                    (
                        InputKey::AiHttpApiKey,
                        &self.state.ai_http_api_key,
                        "API key or $ENV_VAR",
                        false,
                    ),
                ],
                window,
                cx,
            );
        }

        if let Some(ref rd) = self.state.rename_dialog {
            ensure_inputs(
                inputs,
                [(
                    InputKey::RenameDialog,
                    &rd.current_name,
                    "Enter name...",
                    false,
                )],
                window,
                cx,
            );
        }
        if let Some(ref md) = self.state.move_to_dialog {
            ensure_inputs(
                inputs,
                [(
                    InputKey::MoveToSearch,
                    &md.search_query,
                    "Type to filter destination folders...",
                    false,
                )],
                window,
                cx,
            );
        }
        if let Some(ref ir) = self.state.inline_rename {
            ensure_inputs(
                inputs,
                [(
                    InputKey::InlineRename,
                    &ir.current_value,
                    "Enter name...",
                    false,
                )],
                window,
                cx,
            );
        }

        if let Some(ref dlg) = self.state.editor_dialog {
            let fields: Vec<(usize, &str, &'static str)> = match dlg {
                EditorDialogState::AddHeader { key, value, .. }
                | EditorDialogState::EditHeader { key, value, .. } => {
                    vec![(0, key, "Header Name"), (1, value, "Header Value")]
                }
                EditorDialogState::AddParam { key, value, .. }
                | EditorDialogState::EditParam { key, value, .. } => {
                    vec![(0, key, "Key"), (1, value, "Value")]
                }
                EditorDialogState::EditBody { content } => {
                    vec![(0, content, "{\n  \"key\": \"value\"\n}")]
                }
                EditorDialogState::EditBearerAuth { token } => {
                    vec![(0, token, "eyJhbGciOi...")]
                }
                EditorDialogState::EditBasicAuth {
                    username, password, ..
                } => vec![(0, username, "Username"), (1, password, "Password")],
                EditorDialogState::EditApiKeyAuth { key, value, .. } => {
                    vec![(0, key, "e.g. X-API-Key"), (1, value, "secret_key_123")]
                }
                EditorDialogState::EditAwsSigV4 {
                    access_key,
                    secret_key,
                    region,
                    service,
                    session_token,
                    ..
                } => vec![
                    (0, access_key, "AKIA..."),
                    (1, secret_key, "wJalrXUtnFEMI..."),
                    (2, region, "us-east-1"),
                    (3, service, "execute-api"),
                    (4, session_token, "AQoDYXdz..."),
                ],
                EditorDialogState::EditOAuth2 {
                    access_token,
                    grant_type,
                    token_url,
                    client_id,
                    client_secret,
                    ..
                } => vec![
                    (0, access_token, "ya29..."),
                    (1, grant_type, "authorization_code"),
                    (2, token_url, "https://auth.example.com/token"),
                    (3, client_id, "client_123"),
                    (4, client_secret, "secret_456"),
                ],
                EditorDialogState::AddFormParam { key, value, .. } => {
                    vec![(0, key, "key"), (1, value, "value")]
                }
                EditorDialogState::AddMultipartField {
                    name,
                    value,
                    file_path,
                    ..
                } => vec![
                    (0, name, "name"),
                    (1, value, "value"),
                    (2, file_path, "path/to/file.bin"),
                ],
            };
            ensure_inputs(
                inputs,
                fields
                    .into_iter()
                    .map(|(idx, val, ph)| (InputKey::EditorDialogField(idx), val, ph, false)),
                window,
                cx,
            );
        }
    }

    pub(super) fn sync_sidebar_tree(&mut self, cx: &mut Context<Self>) {
        let sig = compute_sidebar_tree_sig(&self.state);
        if sig != self.sidebar_tree_sig {
            self.sidebar_tree_sig = sig;
            let (items, meta) = SidebarView::build_tree_items(&self.state);
            self.sidebar_tree_meta = Rc::new(meta);
            self.sidebar_tree_state.update(cx, |ts, cx| {
                ts.set_items(items, cx);
            });
        }
    }
}

pub(crate) fn compute_sidebar_tree_sig(state: &AuraAppState) -> String {
    let mut sig = String::new();
    for node in &state.workspace_store.tree {
        append_tree_sig(node, &mut sig);
    }
    if sig.is_empty() {
        for col in &state.collections {
            sig.push_str(&col.id);
            sig.push('|');
            sig.push_str(&col.name);
            sig.push(':');
            for req in &col.requests {
                sig.push_str(&req.id);
                sig.push('|');
                sig.push_str(&req.name);
                sig.push('|');
                sig.push_str(req.method.as_str());
                sig.push(',');
            }
        }
    }
    sig
}

fn append_tree_sig(node: &crate::stores::workspace_store::WorkspaceTreeNode, out: &mut String) {
    match node {
        crate::stores::workspace_store::WorkspaceTreeNode::Folder {
            path,
            is_expanded,
            children,
            ..
        } => {
            out.push_str("D:");
            out.push_str(&path.to_string_lossy());
            out.push(if *is_expanded { '1' } else { '0' });
            out.push(';');
            for c in children {
                append_tree_sig(c, out);
            }
        }
        crate::stores::workspace_store::WorkspaceTreeNode::Request { path, method, .. } => {
            out.push_str("F:");
            out.push_str(&path.to_string_lossy());
            out.push(':');
            out.push_str(method.as_str());
            out.push(';');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compute_sidebar_tree_sig;
    use crate::app_state::AuraAppState;
    use aura_core::model::{AuraRequest, Collection, HttpMethod};

    #[test]
    fn compute_sidebar_tree_sig_reflects_collection_request_name_and_method_changes() {
        let mut state = AuraAppState::new();
        let mut col = Collection {
            id: "c1".to_string(),
            name: "Users".to_string(),
            auth: aura_core::model::AuthConfig::None,
            variables: std::collections::HashMap::new(),
            requests: Vec::new(),
            folders: Vec::new(),
        };
        col.requests.push(AuraRequest::new(
            "Get Users",
            HttpMethod::GET,
            "https://example.com",
        ));
        state.collections.push(col);

        let sig1 = compute_sidebar_tree_sig(&state);
        state.collections[0].requests[0].method = HttpMethod::POST;
        state.collections[0].requests[0].name = "Create User".to_string();
        let sig2 = compute_sidebar_tree_sig(&state);

        assert_ne!(sig1, sig2);
    }
}
