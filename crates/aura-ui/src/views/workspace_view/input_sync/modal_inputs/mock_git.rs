use crate::input_registry::InputKey;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_mock_and_git_modal_inputs(
        &self,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
    }
}
