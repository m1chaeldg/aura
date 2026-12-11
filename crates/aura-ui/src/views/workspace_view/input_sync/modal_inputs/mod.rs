mod load_tester;
mod mock_git;
mod security_network;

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
                        inputs.ensure_input(
                            InputKey::EnvAwsProfile,
                            &env_ed.aws_profile_input,
                            "AWS profile (optional, e.g. dev)",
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
                                    "secret value or vault:// / aws-sm:// / aws-creds:// / keepass:// URI"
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
                crate::app_state::ImportFormatTab::Insomnia => {
                    "Paste Insomnia v4/v5 JSON or YAML export, or choose a file"
                }
                crate::app_state::ImportFormatTab::Bruno => {
                    "Paste Bruno JSON or .bru request, or choose a Bruno folder / file"
                }
                crate::app_state::ImportFormatTab::Auto => {
                    "Paste cURL, Postman JSON, Insomnia JSON/YAML, Bruno JSON/.bru, or choose a folder/file"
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
        self.sync_security_and_network_modal_inputs(inputs, window, cx);
        self.sync_mock_and_git_modal_inputs(inputs, window, cx);
        self.sync_load_tester_modal_inputs(inputs, window, cx);
    }
}
