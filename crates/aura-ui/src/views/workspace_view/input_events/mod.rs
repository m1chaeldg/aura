mod dialog_fields;
mod input_change;
mod load_ai_change;

use super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use gpui::*;
use gpui_kit::component::input::{EditorState, InputEvent, InputState, TextareaState};

impl AuraWorkspaceView {
    pub(super) fn handle_input_event(
        &mut self,
        key: &InputKey,
        state: &Entity<InputState>,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let val = state.read(cx).value().to_string();
                if matches!(key, InputKey::Url)
                    && val.trim_start().to_ascii_lowercase().starts_with("curl ")
                    && self.state.import_curl_into_active_tab(&val).is_ok()
                {
                    self.schedule_auto_save(cx);
                    self.inputs
                        .set_template_context(self.state.active_template_context());
                    self.inputs.sync_all_template_highlights(cx);
                    cx.notify();
                    return;
                }
                if let Some(target) = key.to_active_target() {
                    self.state.set_input_text_for(target, val);
                    self.schedule_auto_save(cx);
                } else {
                    self.handle_untargeted_input_change(key, val, cx);
                }
                self.inputs
                    .set_template_context(self.state.active_template_context());
                self.inputs.sync_all_template_highlights(cx);
                cx.notify();
            }
            InputEvent::PressEnter { .. } => match key {
                InputKey::Url => {
                    self.dispatch_send_request(cx);
                }
                InputKey::CommandPaletteSearch => {
                    self.handle_palette_execution(cx);
                    cx.notify();
                }
                InputKey::RenameDialog => {
                    self.confirm_rename_action(cx);
                }
                InputKey::MoveToSearch => {
                    self.confirm_move_to_action(cx);
                }
                InputKey::InlineRename => {
                    self.state.inline_rename = None;
                    cx.notify();
                }
                InputKey::EditorDialogField(_) => {
                    self.state.confirm_editor_dialog();
                    self.schedule_auto_save(cx);
                    cx.notify();
                }
                _ => {}
            },
            InputEvent::Focus => {
                if let Some(target) = key.to_active_target() {
                    self.state.set_active_input(Some(target));
                    cx.notify();
                }
            }
            InputEvent::Blur => {
                if let Some(target) = key.to_active_target() {
                    if self.state.active_input_target.as_ref() == Some(&target) {
                        self.state.blur_active_input();
                        cx.notify();
                    }
                }
            }
        }
    }

    pub(super) fn handle_textarea_event(
        &mut self,
        key: &InputKey,
        state: &Entity<TextareaState>,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let val = state.read(cx).value().to_string();
                if let Some(target) = key.to_active_target() {
                    self.state.set_input_text_for(target, val);
                    self.schedule_auto_save(cx);
                    cx.notify();
                } else if matches!(key, InputKey::EnvCode) {
                    self.state.update_environment_code_buffer(val);
                    cx.notify();
                } else if matches!(key, InputKey::GlobalProxyBypass) {
                    self.state.set_global_proxy_bypass_rules(&val);
                    cx.notify();
                }
            }
            InputEvent::Focus => {
                if let Some(target) = key.to_active_target() {
                    self.state.set_active_input(Some(target));
                    cx.notify();
                }
            }
            InputEvent::Blur => {
                if let Some(target) = key.to_active_target() {
                    if self.state.active_input_target.as_ref() == Some(&target) {
                        self.state.blur_active_input();
                        cx.notify();
                    }
                }
            }
            InputEvent::PressEnter { .. } => {}
        }
    }

    pub(super) fn handle_editor_event(
        &mut self,
        key: &InputKey,
        state: &Entity<EditorState>,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let val = state.read(cx).value().to_string();
                if let Some(target) = key.to_active_target() {
                    self.state.set_input_text_for(target, val);
                    self.schedule_auto_save(cx);
                    self.inputs
                        .set_template_context(self.state.active_template_context());
                    self.inputs.sync_all_template_highlights(cx);
                    cx.notify();
                } else if matches!(key, InputKey::EnvCode) {
                    self.state.update_environment_code_buffer(val);
                    self.inputs
                        .set_template_context(self.state.active_template_context());
                    self.inputs.sync_all_template_highlights(cx);
                    cx.notify();
                } else {
                    match key {
                        InputKey::GraphQLQuery => {
                            self.state.set_graphql_query(val);
                            self.schedule_auto_save(cx);
                        }
                        InputKey::GraphQLVariables => {
                            self.state.set_graphql_variables(val);
                            self.schedule_auto_save(cx);
                        }
                        InputKey::WsMessageInput => {
                            self.state.ws_composer_text = val;
                        }
                        InputKey::MockRuleBody | InputKey::MockTomlCode => {
                            self.handle_untargeted_input_change(key, val, cx);
                            return;
                        }
                        InputKey::GrpcPayload => {
                            if let Some(tab) = self.state.tabs.get_mut(self.state.active_tab_index)
                            {
                                let cfg = tab
                                    .request
                                    .grpc
                                    .get_or_insert_with(aura_core::model::GrpcConfig::default);
                                cfg.payload = val;
                                tab.mark_dirty(true);
                                tab.sync_spec_from_request();
                            }
                            self.schedule_auto_save(cx);
                        }
                        InputKey::WsdlImportText => {
                            if let Some(ref mut dlg) = self.state.wsdl_import_dialog {
                                dlg.wsdl_text = val;
                                dlg.error = None;
                            }
                        }
                        InputKey::ImportText => {
                            if let Some(ref mut dlg) = self.state.import_dialog {
                                dlg.text_input = val;
                                dlg.error = None;
                            }
                        }
                        _ => {}
                    }
                    self.inputs
                        .set_template_context(self.state.active_template_context());
                    self.inputs.sync_all_template_highlights(cx);
                    cx.notify();
                }
            }
            InputEvent::Focus => {
                if let Some(target) = key.to_active_target() {
                    self.state.set_active_input(Some(target));
                    cx.notify();
                }
            }
            InputEvent::Blur => {
                if let Some(target) = key.to_active_target() {
                    if self.state.active_input_target.as_ref() == Some(&target) {
                        self.state.blur_active_input();
                        cx.notify();
                    }
                }
            }
            InputEvent::PressEnter { .. } => {}
        }
    }
}
