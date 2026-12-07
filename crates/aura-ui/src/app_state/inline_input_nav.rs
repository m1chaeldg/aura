use super::{ActiveInputTarget, AuraAppState};

impl AuraAppState {
    fn advance_or_add_param(&mut self, idx: usize) {
        let total = self
            .tabs
            .get(self.active_tab_index)
            .map(|t| t.request.params.len())
            .unwrap_or(0);
        if idx + 1 < total {
            self.active_input_target = Some(ActiveInputTarget::ParamKey(idx + 1));
        } else {
            self.add_param(String::new(), String::new());
            let new_idx = self
                .tabs
                .get(self.active_tab_index)
                .map(|t| t.request.params.len().saturating_sub(1))
                .unwrap_or(0);
            self.active_input_target = Some(ActiveInputTarget::ParamKey(new_idx));
        }
    }

    fn advance_or_add_header(&mut self, idx: usize) {
        let total = self
            .tabs
            .get(self.active_tab_index)
            .map(|t| t.request.headers.len())
            .unwrap_or(0);
        if idx + 1 < total {
            self.active_input_target = Some(ActiveInputTarget::HeaderKey(idx + 1));
        } else {
            self.add_header(String::new(), String::new());
            let new_idx = self
                .tabs
                .get(self.active_tab_index)
                .map(|t| t.request.headers.len().saturating_sub(1))
                .unwrap_or(0);
            self.active_input_target = Some(ActiveInputTarget::HeaderKey(new_idx));
        }
    }

    fn advance_or_add_form_param(&mut self, idx: usize) {
        let total = self
            .tabs
            .get(self.active_tab_index)
            .and_then(|t| match &t.request.body {
                aura_core::model::BodyType::FormUrlEncoded(items) => Some(items.len()),
                _ => None,
            })
            .unwrap_or(0);
        if idx + 1 < total {
            self.active_input_target = Some(ActiveInputTarget::FormParamKey(idx + 1));
        } else {
            self.add_form_urlencoded_param(String::new(), String::new());
            let new_idx = self
                .tabs
                .get(self.active_tab_index)
                .and_then(|t| match &t.request.body {
                    aura_core::model::BodyType::FormUrlEncoded(items) => {
                        Some(items.len().saturating_sub(1))
                    }
                    _ => None,
                })
                .unwrap_or(0);
            self.active_input_target = Some(ActiveInputTarget::FormParamKey(new_idx));
        }
    }

    pub fn tab_next_input(&mut self, shift: bool) {
        let Some(target) = self.active_input_target.clone() else {
            return;
        };

        if shift {
            match target {
                ActiveInputTarget::ParamValue(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::ParamKey(idx));
                }
                ActiveInputTarget::ParamKey(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::ParamValue(idx - 1));
                }
                ActiveInputTarget::PathParamValue(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::PathParamKey(idx));
                }
                ActiveInputTarget::PathParamKey(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::PathParamValue(idx - 1));
                }
                ActiveInputTarget::HeaderValue(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::HeaderKey(idx));
                }
                ActiveInputTarget::HeaderKey(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::HeaderValue(idx - 1));
                }
                ActiveInputTarget::FormParamValue(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::FormParamKey(idx));
                }
                ActiveInputTarget::FormParamKey(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::FormParamValue(idx - 1));
                }
                ActiveInputTarget::AssertExpected(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::AssertExpr(idx));
                }
                ActiveInputTarget::AssertExpr(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::AssertExpected(idx - 1));
                }
                ActiveInputTarget::AuthBasicPassword => {
                    self.active_input_target = Some(ActiveInputTarget::AuthBasicUsername);
                }
                ActiveInputTarget::AuthApiKeyValue => {
                    self.active_input_target = Some(ActiveInputTarget::AuthApiKeyName);
                }
                ActiveInputTarget::AuthAwsField(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::AuthAwsField(idx - 1));
                }
                ActiveInputTarget::AuthOAuth2Field(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::AuthOAuth2Field(idx - 1));
                }
                ActiveInputTarget::AuthSchemeField(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::AuthSchemeField(idx - 1));
                }
                ActiveInputTarget::SettingCertField(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::SettingCertField(idx - 1));
                }
                ActiveInputTarget::SettingProxyField(idx) if idx > 0 => {
                    self.active_input_target = Some(ActiveInputTarget::SettingProxyField(idx - 1));
                }
                _ => {}
            }
        } else {
            match target {
                ActiveInputTarget::ParamKey(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::ParamValue(idx));
                }
                ActiveInputTarget::ParamValue(idx) => self.advance_or_add_param(idx),
                ActiveInputTarget::PathParamKey(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::PathParamValue(idx));
                }
                ActiveInputTarget::PathParamValue(idx) => {
                    let len = self
                        .tabs
                        .get(self.active_tab_index)
                        .map(|t| t.request.path_params.len())
                        .unwrap_or(0);
                    if idx + 1 < len {
                        self.active_input_target = Some(ActiveInputTarget::PathParamKey(idx + 1));
                    }
                }
                ActiveInputTarget::HeaderKey(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::HeaderValue(idx));
                }
                ActiveInputTarget::HeaderValue(idx) => self.advance_or_add_header(idx),
                ActiveInputTarget::FormParamKey(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::FormParamValue(idx));
                }
                ActiveInputTarget::FormParamValue(idx) => self.advance_or_add_form_param(idx),
                ActiveInputTarget::AuthBasicUsername => {
                    self.active_input_target = Some(ActiveInputTarget::AuthBasicPassword);
                }
                ActiveInputTarget::AuthBasicPassword => {
                    self.active_input_target = Some(ActiveInputTarget::AuthBasicUsername);
                }
                ActiveInputTarget::AuthApiKeyName => {
                    self.active_input_target = Some(ActiveInputTarget::AuthApiKeyValue);
                }
                ActiveInputTarget::AuthApiKeyValue => {
                    self.active_input_target = Some(ActiveInputTarget::AuthApiKeyName);
                }
                ActiveInputTarget::AuthAwsField(idx) => {
                    self.active_input_target = Some(ActiveInputTarget::AuthAwsField((idx + 1) % 7));
                }
                ActiveInputTarget::AuthOAuth2Field(idx) => {
                    self.active_input_target =
                        Some(ActiveInputTarget::AuthOAuth2Field((idx + 1) % 10));
                }
                ActiveInputTarget::AuthSchemeField(idx) => {
                    self.active_input_target =
                        Some(ActiveInputTarget::AuthSchemeField((idx + 1) % 6));
                }
                ActiveInputTarget::SettingCertField(idx) => {
                    self.active_input_target =
                        Some(ActiveInputTarget::SettingCertField((idx + 1) % 4));
                }
                ActiveInputTarget::SettingProxyField(idx) => {
                    self.active_input_target =
                        Some(ActiveInputTarget::SettingProxyField((idx + 1) % 5));
                }
                ActiveInputTarget::BodyText
                | ActiveInputTarget::PreRequestScript
                | ActiveInputTarget::PostResponseScript
                | ActiveInputTarget::TestScript
                | ActiveInputTarget::SpecText => {
                    self.type_char_into_active(' ');
                    self.type_char_into_active(' ');
                }
                _ => {}
            }
        }
    }

    pub fn enter_active_input(&mut self) {
        let Some(target) = self.active_input_target.clone() else {
            return;
        };

        match target {
            ActiveInputTarget::BodyText
            | ActiveInputTarget::PreRequestScript
            | ActiveInputTarget::PostResponseScript
            | ActiveInputTarget::TestScript
            | ActiveInputTarget::SpecText => {
                self.type_char_into_active('\n');
            }
            ActiveInputTarget::ParamKey(idx) => {
                self.active_input_target = Some(ActiveInputTarget::ParamValue(idx));
            }
            ActiveInputTarget::ParamValue(idx) => self.advance_or_add_param(idx),
            ActiveInputTarget::PathParamKey(idx) => {
                self.active_input_target = Some(ActiveInputTarget::PathParamValue(idx));
            }
            ActiveInputTarget::HeaderKey(idx) => {
                self.active_input_target = Some(ActiveInputTarget::HeaderValue(idx));
            }
            ActiveInputTarget::HeaderValue(idx) => self.advance_or_add_header(idx),
            _ => {
                self.blur_active_input();
            }
        }
    }

    pub fn add_new_param_and_focus(&mut self) {
        let new_idx = self
            .tabs
            .get(self.active_tab_index)
            .map(|t| t.request.params.len())
            .unwrap_or(0);
        self.add_param(String::new(), String::new());
        self.active_input_target = Some(ActiveInputTarget::ParamKey(new_idx));
    }

    pub fn add_new_header_and_focus(&mut self) {
        let new_idx = self
            .tabs
            .get(self.active_tab_index)
            .map(|t| t.request.headers.len())
            .unwrap_or(0);
        self.add_header(String::new(), String::new());
        self.active_input_target = Some(ActiveInputTarget::HeaderKey(new_idx));
    }

    pub fn add_new_form_param_and_focus(&mut self) {
        let new_idx = self
            .tabs
            .get(self.active_tab_index)
            .and_then(|t| match &t.request.body {
                aura_core::model::BodyType::FormUrlEncoded(items) => Some(items.len()),
                _ => None,
            })
            .unwrap_or(0);
        self.add_form_urlencoded_param(String::new(), String::new());
        self.active_input_target = Some(ActiveInputTarget::FormParamKey(new_idx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AuraAppState;

    #[test]
    fn tab_next_input_reaches_all_aws_sigv4_fields() {
        let mut state = AuraAppState::new();
        state.new_request();
        state.active_input_target = Some(ActiveInputTarget::AuthAwsField(4));
        state.tab_next_input(false);
        assert_eq!(
            state.active_input_target,
            Some(ActiveInputTarget::AuthAwsField(5))
        );

        state.active_input_target = Some(ActiveInputTarget::AuthAwsField(6));
        state.tab_next_input(false);
        assert_eq!(
            state.active_input_target,
            Some(ActiveInputTarget::AuthAwsField(0))
        );
    }

    #[test]
    fn tab_next_input_on_out_of_bounds_param_focuses_newly_added_row() {
        let mut state = AuraAppState::new();
        state.new_request();
        state.add_param("a", "1");
        assert_eq!(state.tabs[0].request.params.len(), 1);

        state.active_input_target = Some(ActiveInputTarget::ParamValue(5));
        state.tab_next_input(false);
        assert_eq!(state.tabs[0].request.params.len(), 2);
        assert_eq!(
            state.active_input_target,
            Some(ActiveInputTarget::ParamKey(1))
        );
    }

    #[test]
    fn tab_next_input_on_out_of_bounds_header_focuses_newly_added_row() {
        let mut state = AuraAppState::new();
        state.new_request();
        state.add_header("X-A", "1");

        state.active_input_target = Some(ActiveInputTarget::HeaderValue(4));
        state.tab_next_input(false);
        assert_eq!(state.tabs[0].request.headers.len(), 2);
        assert_eq!(
            state.active_input_target,
            Some(ActiveInputTarget::HeaderKey(1))
        );
    }

    #[test]
    fn enter_active_input_on_out_of_bounds_param_focuses_newly_added_row() {
        let mut state = AuraAppState::new();
        state.new_request();
        state.add_param("a", "1");

        state.active_input_target = Some(ActiveInputTarget::ParamValue(3));
        state.enter_active_input();
        assert_eq!(state.tabs[0].request.params.len(), 2);
        assert_eq!(
            state.active_input_target,
            Some(ActiveInputTarget::ParamKey(1))
        );
    }

    #[test]
    fn inline_input_edit_roundtrip_and_utf8() {
        let mut state = AuraAppState::new();
        state.new_request();

        state.active_input_target = Some(ActiveInputTarget::Url);
        state.set_active_input_text("https://example.com/café".into());
        state.type_char_into_active('🚀');
        assert_eq!(
            state.get_active_input_text().as_deref(),
            Some("https://example.com/café🚀")
        );
        state.backspace_active();
        assert_eq!(
            state.get_active_input_text().as_deref(),
            Some("https://example.com/café")
        );
        state.paste_text_into_active("?q=1");
        assert_eq!(
            state.get_active_input_text().as_deref(),
            Some("https://example.com/café?q=1")
        );
        assert_eq!(state.tabs[0].request.params.len(), 1);
        assert_eq!(state.tabs[0].request.params[0].key, "q");
        assert_eq!(state.tabs[0].request.params[0].value, "1");
    }

    #[test]
    fn inline_input_edit_setting_timeout_supports_char_and_backspace() {
        let mut state = AuraAppState::new();
        state.new_request();
        state.active_input_target = Some(ActiveInputTarget::SettingTimeout);
        state.set_active_input_text("500".into());
        state.type_char_into_active('0');
        assert_eq!(state.get_active_input_text().as_deref(), Some("5000"));
        assert_eq!(state.tabs[0].request.settings.timeout_ms, Some(5000));
        state.backspace_active();
        assert_eq!(state.get_active_input_text().as_deref(), Some("500"));
        assert_eq!(state.tabs[0].request.settings.timeout_ms, Some(500));
    }
}
