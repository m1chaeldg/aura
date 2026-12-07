mod auth_settings;
mod import_pickers;
mod protocols;

use super::AuraWorkspaceView;
use crate::views::RequestEditorAction;
use gpui::*;

impl AuraWorkspaceView {
    pub fn handle_request_editor_action(
        &mut self,
        action: RequestEditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            RequestEditorAction::SelectTab(tab) => {
                self.state.set_editor_tab(tab);
            }
            RequestEditorAction::ToggleHeader(idx) => {
                self.state.toggle_header(idx);
            }
            RequestEditorAction::RemoveHeader(idx) => {
                self.state.remove_header(idx);
            }
            RequestEditorAction::OpenAddHeader => {
                self.state.add_new_header_and_focus();
            }
            RequestEditorAction::AddHeaderDirect => {
                self.state.add_new_header_and_focus();
            }
            RequestEditorAction::FocusHeaderKey(idx) => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::HeaderKey(idx)));
            }
            RequestEditorAction::FocusHeaderVal(idx) => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::HeaderValue(idx)));
            }
            RequestEditorAction::OpenEditHeader(idx) => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::HeaderKey(idx)));
            }
            RequestEditorAction::AddPresetHeader(k, v) => {
                self.state.add_header(k, v);
            }
            RequestEditorAction::ToggleParam(idx) => {
                self.state.toggle_param(idx);
            }
            RequestEditorAction::RemoveParam(idx) => {
                self.state.remove_param(idx);
            }
            RequestEditorAction::OpenAddParam => {
                self.state.add_new_param_and_focus();
            }
            RequestEditorAction::AddParamDirect => {
                self.state.add_new_param_and_focus();
            }
            RequestEditorAction::FocusParamKey(idx) => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::ParamKey(idx)));
            }
            RequestEditorAction::FocusParamVal(idx) => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::ParamValue(idx)));
            }
            RequestEditorAction::OpenEditParam(idx) => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::ParamKey(idx)));
            }
            RequestEditorAction::TogglePathParam(idx) => {
                self.state.toggle_path_param(idx);
            }
            RequestEditorAction::RemovePathParam(idx) => {
                self.state.remove_path_param(idx);
            }
            RequestEditorAction::SetBodyType(name) => {
                self.state.set_body_type(name);
                self.state.close_body_format_dropdown();
            }
            RequestEditorAction::ToggleBodyFormatDropdown => {
                self.state.toggle_body_format_dropdown();
            }
            RequestEditorAction::DismissBodyFormatDropdown => {
                self.state.close_body_format_dropdown();
            }
            RequestEditorAction::OpenEditBody => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::BodyText));
            }
            RequestEditorAction::FocusBody => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::BodyText));
            }
            RequestEditorAction::FormatJsonBody => {
                if let Err(e) = self.state.format_active_json_body() {
                    self.state.status_message = Some(e);
                } else {
                    self.state.status_message = Some("JSON formatted".to_string());
                }
            }
            RequestEditorAction::ClearBody => {
                self.state.set_body_content(String::new());
            }
            RequestEditorAction::OpenAddFormParam => {
                self.state.add_new_form_param_and_focus();
            }
            RequestEditorAction::AddFormParamDirect => {
                self.state.add_new_form_param_and_focus();
            }
            RequestEditorAction::FocusFormParamKey(idx) => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::FormParamKey(idx)));
            }
            RequestEditorAction::FocusFormParamVal(idx) => {
                self.state.set_active_input(Some(
                    crate::app_state::ActiveInputTarget::FormParamValue(idx),
                ));
            }
            RequestEditorAction::ToggleFormParam(idx) => {
                self.state.toggle_form_urlencoded_param(idx);
            }
            RequestEditorAction::RemoveFormParam(idx) => {
                self.state.remove_form_urlencoded_param(idx);
            }
            RequestEditorAction::OpenAddMultipart => {
                self.state.add_multipart_field(
                    "field".to_string(),
                    Some("value".to_string()),
                    None,
                    None,
                );
            }
            RequestEditorAction::AddMultipartDirect => {
                self.state.add_multipart_field(
                    "field".to_string(),
                    Some("value".to_string()),
                    None,
                    None,
                );
            }
            RequestEditorAction::RemoveMultipart(idx) => {
                self.state.remove_multipart_field(idx);
            }
            RequestEditorAction::SetAuthType(name) => {
                self.state.set_auth_type(name);
            }
            RequestEditorAction::OpenEditAuth => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::AuthBearerToken));
            }
            RequestEditorAction::FocusAuthField(target) => {
                self.state.set_active_input(Some(target));
            }
            RequestEditorAction::SelectScriptSubTab(sub) => {
                self.state.set_script_sub_tab(sub);
            }
            RequestEditorAction::ToggleScriptReference => {
                self.state.toggle_script_reference();
            }
            RequestEditorAction::SetReferenceCategory(cat) => {
                self.state.reference_category = cat;
            }
            RequestEditorAction::SearchInEditor(key) => {
                self.inputs.focus_editor(&key, window, cx);
                window.dispatch_action(Box::new(gpui_kit::component::input::Search), cx);
            }
            RequestEditorAction::TriggerAutocomplete(key) => {
                self.inputs.focus_editor(&key, window, cx);
                window.dispatch_action(Box::new(gpui_kit::component::input::ShowCompletions), cx);
            }
            RequestEditorAction::InsertDynamicSnippet(key, snippet) => {
                match key {
                    crate::input_registry::InputKey::PreRequestScript => {
                        self.state.append_script_snippet(true, &snippet);
                    }
                    crate::input_registry::InputKey::PostResponseScript => {
                        self.state.append_script_snippet(false, &snippet);
                    }
                    crate::input_registry::InputKey::TestScript => {
                        self.state.append_test_snippet(&snippet);
                    }
                    crate::input_registry::InputKey::SpecText => {
                        self.state.append_spec_snippet(&snippet);
                    }
                    _ => {}
                }
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::FocusScript(sub) => match sub {
                crate::app_state::ScriptSubTab::PreRequest => {
                    self.state.set_active_input(Some(
                        crate::app_state::ActiveInputTarget::PreRequestScript,
                    ));
                }
                crate::app_state::ScriptSubTab::PostResponse => {
                    self.state.set_active_input(Some(
                        crate::app_state::ActiveInputTarget::PostResponseScript,
                    ));
                }
            },
            RequestEditorAction::InsertScriptSnippet(is_pre, snippet) => {
                self.state.append_script_snippet(is_pre, snippet);
            }
            RequestEditorAction::TogglePreRequestEnabled => {
                self.state.toggle_pre_request_enabled();
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::TogglePostResponseEnabled => {
                self.state.toggle_post_response_enabled();
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::FocusTests => {
                self.state
                    .set_active_input(Some(crate::app_state::ActiveInputTarget::TestScript));
            }
            RequestEditorAction::InsertTestSnippet(snippet) => {
                self.state.append_test_snippet(snippet);
            }
            RequestEditorAction::ToggleTestsEnabled => {
                self.state.toggle_tests_enabled();
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::RunTests => match self.state.run_active_tests() {
                Ok(n) => {
                    self.state.status_message = Some(format!("Ran tests: {n} assertions evaluated"))
                }
                Err(e) => self.state.status_message = Some(e),
            },
            RequestEditorAction::AddAssertion => {
                self.state.add_declarative_assertion();
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::ToggleAssertion(idx) => {
                self.state.toggle_declarative_assertion(idx);
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::RemoveAssertion(idx) => {
                self.state.remove_declarative_assertion(idx);
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::CycleAssertionOperator(idx) => {
                self.state.cycle_assertion_operator(idx);
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::AddPresetAssertion(expr, op, expected) => {
                self.state.add_preset_assertion(expr, op, expected);
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::AddExtractor => {
                self.state.add_native_extractor();
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::ToggleExtractor(idx) => {
                self.state.toggle_native_extractor(idx);
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::RemoveExtractor(idx) => {
                self.state.remove_native_extractor(idx);
                self.schedule_auto_save(cx);
            }
            RequestEditorAction::CycleExtractorType(idx) => {
                self.state.cycle_extractor_type(idx);
                self.schedule_auto_save(cx);
            }
            other => {
                if !self.handle_auth_settings_editor_action(&other, window, cx) {
                    self.handle_protocol_editor_action(other, cx);
                }
            }
        }
        if self.state.is_active_tab_dirty() {
            self.schedule_auto_save(cx);
        }
        cx.notify();
    }
}
