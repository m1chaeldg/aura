use super::security_actions::FieldOp;
use super::{ActiveInputTarget, AuraAppState};

fn apply_str_op(s: &mut String, op: FieldOp<'_>) {
    match op {
        FieldOp::PushChar(c) => s.push(c),
        FieldOp::PopChar => {
            s.pop();
        }
        FieldOp::PushStr(t) => s.push_str(t),
        FieldOp::SetStr(t) => *s = t,
    }
}

fn apply_opt_str_op(opt: &mut Option<String>, op: FieldOp<'_>, empty_as_none: bool) {
    match op {
        FieldOp::PushChar(c) => {
            if let Some(s) = opt {
                s.push(c);
            } else {
                *opt = Some(c.to_string());
            }
        }
        FieldOp::PopChar => {
            if let Some(s) = opt {
                s.pop();
                if empty_as_none && s.is_empty() {
                    *opt = None;
                }
            }
        }
        FieldOp::PushStr(t) => {
            if let Some(s) = opt {
                s.push_str(t);
            } else if !empty_as_none || !t.is_empty() {
                *opt = Some(t.to_string());
            }
        }
        FieldOp::SetStr(t) => {
            *opt = if empty_as_none && t.is_empty() {
                None
            } else {
                Some(t)
            };
        }
    }
}

impl AuraAppState {
    pub fn type_char_into_active(&mut self, c: char) {
        if let Some(target) = self.active_input_target.clone() {
            self.apply_active_input_op(&target, FieldOp::PushChar(c));
        }
    }

    pub fn backspace_active(&mut self) {
        if let Some(target) = self.active_input_target.clone() {
            self.apply_active_input_op(&target, FieldOp::PopChar);
        }
    }

    /// Pastes a text string (such as from system clipboard) into the currently active input target.
    pub fn paste_text_into_active(&mut self, text: &str) {
        if let Some(target) = self.active_input_target.clone() {
            self.apply_active_input_op(&target, FieldOp::PushStr(text));
        }
    }

    /// Sets the text content of a specific input target without altering `active_input_target`.
    pub fn set_input_text_for(&mut self, target: ActiveInputTarget, text: String) {
        self.apply_active_input_op(&target, FieldOp::SetStr(text));
    }

    /// Sets the text content of the active input target completely (used by cut / paste / replace).
    pub fn set_active_input_text(&mut self, text: String) {
        if let Some(target) = self.active_input_target.clone() {
            self.apply_active_input_op(&target, FieldOp::SetStr(text));
        }
    }

    /// Retrieves current text content of the active input target for clipboard copying.
    pub fn get_active_input_text(&self) -> Option<String> {
        let target = self.active_input_target.as_ref()?;
        let tab = self.tabs.get(self.active_tab_index)?;

        match target {
            ActiveInputTarget::Url => Some(tab.request.url.clone()),
            ActiveInputTarget::ParamKey(idx) => tab.request.params.get(*idx).map(|p| p.key.clone()),
            ActiveInputTarget::ParamValue(idx) => {
                tab.request.params.get(*idx).map(|p| p.value.clone())
            }
            ActiveInputTarget::PathParamKey(idx) => {
                tab.request.path_params.get(*idx).map(|p| p.key.clone())
            }
            ActiveInputTarget::PathParamValue(idx) => {
                tab.request.path_params.get(*idx).map(|p| p.value.clone())
            }
            ActiveInputTarget::HeaderKey(idx) => {
                tab.request.headers.get(*idx).map(|h| h.key.clone())
            }
            ActiveInputTarget::HeaderValue(idx) => {
                tab.request.headers.get(*idx).map(|h| h.value.clone())
            }
            ActiveInputTarget::AssertExpr(idx) => tab
                .request
                .scripts
                .assertions
                .get(*idx)
                .map(|a| a.expression.clone()),
            ActiveInputTarget::AssertExpected(idx) => tab
                .request
                .scripts
                .assertions
                .get(*idx)
                .map(|a| a.expected.clone()),
            ActiveInputTarget::ExtractorVar(idx) => {
                tab.request.extractors.get(*idx).map(|e| e.variable.clone())
            }
            ActiveInputTarget::ExtractorExpr(idx) => tab
                .request
                .extractors
                .get(*idx)
                .map(|e| e.expression.clone()),
            ActiveInputTarget::FormParamKey(idx) => {
                if let aura_core::model::BodyType::FormUrlEncoded(items) = &tab.request.body {
                    items.get(*idx).map(|item| item.key.clone())
                } else {
                    None
                }
            }
            ActiveInputTarget::FormParamValue(idx) => {
                if let aura_core::model::BodyType::FormUrlEncoded(items) = &tab.request.body {
                    items.get(*idx).map(|item| item.value.clone())
                } else {
                    None
                }
            }
            ActiveInputTarget::AuthBearerToken => match &tab.request.auth {
                aura_core::model::AuthConfig::Bearer { token } => Some(token.clone()),
                _ => None,
            },
            ActiveInputTarget::AuthBasicUsername => match &tab.request.auth {
                aura_core::model::AuthConfig::Basic { username, .. } => Some(username.clone()),
                _ => None,
            },
            ActiveInputTarget::AuthBasicPassword => match &tab.request.auth {
                aura_core::model::AuthConfig::Basic { password, .. } => Some(password.clone()),
                _ => None,
            },
            ActiveInputTarget::AuthApiKeyName => match &tab.request.auth {
                aura_core::model::AuthConfig::ApiKey { key, .. } => Some(key.clone()),
                _ => None,
            },
            ActiveInputTarget::AuthApiKeyValue => match &tab.request.auth {
                aura_core::model::AuthConfig::ApiKey { value, .. } => Some(value.clone()),
                _ => None,
            },
            ActiveInputTarget::AuthAwsField(field_idx) => match &tab.request.auth {
                aura_core::model::AuthConfig::AwsSigV4 {
                    profile,
                    credentials_path,
                    access_key,
                    secret_key,
                    region,
                    service,
                    session_token,
                    ..
                } => match *field_idx {
                    0 => Some(access_key.clone()),
                    1 => Some(secret_key.clone()),
                    2 => Some(region.clone()),
                    3 => Some(service.clone()),
                    5 => Some(profile.clone()),
                    6 => Some(credentials_path.clone().unwrap_or_default()),
                    _ => Some(session_token.clone().unwrap_or_default()),
                },
                _ => None,
            },
            ActiveInputTarget::AuthOAuth2Field(field_idx) => {
                super::security_actions::read_oauth2_field(&tab.request.auth, *field_idx)
            }
            ActiveInputTarget::AuthSchemeField(field_idx) => {
                super::security_actions::read_auth_scheme_field(&tab.request.auth, *field_idx)
            }
            ActiveInputTarget::SettingCertField(field_idx) => {
                Some(super::security_actions::read_request_cert_field(
                    tab.request.settings.client_cert.as_ref(),
                    *field_idx,
                ))
            }
            ActiveInputTarget::SettingProxyField(field_idx) => {
                Some(super::network_actions::read_request_proxy_field(
                    tab.request.settings.proxy.as_ref(),
                    *field_idx,
                ))
            }
            ActiveInputTarget::BodyText => match &tab.request.body {
                aura_core::model::BodyType::Json(s)
                | aura_core::model::BodyType::Xml(s)
                | aura_core::model::BodyType::Text(s) => Some(s.clone()),
                aura_core::model::BodyType::Raw { content, .. } => Some(content.clone()),
                _ => Some(tab.request.body.content_str().to_string()),
            },
            ActiveInputTarget::PreRequestScript => Some(tab.request.scripts.pre_request.clone()),
            ActiveInputTarget::PostResponseScript => {
                Some(tab.request.scripts.post_response.clone())
            }
            ActiveInputTarget::TestScript => Some(tab.request.scripts.tests.clone()),
            ActiveInputTarget::SpecText => Some(
                tab.spec_buffer
                    .clone()
                    .unwrap_or_else(|| aura_parser::request_to_spec(&tab.request)),
            ),
            ActiveInputTarget::VariableKey(idx) => {
                tab.variable_rows.get(*idx).map(|(k, _, _)| k.clone())
            }
            ActiveInputTarget::VariableValue(idx) => {
                tab.variable_rows.get(*idx).map(|(_, v, _)| v.clone())
            }
            ActiveInputTarget::SettingTimeout => {
                let (resolved, _) = self.resolve_active_request_settings();
                Some(
                    self.setting_timeout_draft
                        .clone()
                        .unwrap_or_else(|| resolved.timeout_ms.to_string()),
                )
            }
            ActiveInputTarget::SettingMaxRedirects => {
                let (resolved, _) = self.resolve_active_request_settings();
                Some(
                    self.setting_max_redirects_draft
                        .clone()
                        .unwrap_or_else(|| resolved.max_redirects.to_string()),
                )
            }
        }
    }

    fn apply_active_input_op(&mut self, target: &ActiveInputTarget, op: FieldOp<'_>) {
        match target {
            ActiveInputTarget::SettingTimeout => {
                let (resolved, _) = self.resolve_active_request_settings();
                let mut text = self
                    .setting_timeout_draft
                    .clone()
                    .unwrap_or_else(|| resolved.timeout_ms.to_string());
                apply_str_op(&mut text, op);
                self.update_setting_timeout(&text);
                return;
            }
            ActiveInputTarget::SettingMaxRedirects => {
                let (resolved, _) = self.resolve_active_request_settings();
                let mut text = self
                    .setting_max_redirects_draft
                    .clone()
                    .unwrap_or_else(|| resolved.max_redirects.to_string());
                apply_str_op(&mut text, op);
                self.update_setting_max_redirects(&text);
                return;
            }
            _ => {}
        }

        let Some(tab) = self.tabs.get_mut(self.active_tab_index) else {
            return;
        };

        match *target {
            ActiveInputTarget::Url => {
                apply_str_op(&mut tab.request.url, op);
                tab.mark_dirty(true);
                Self::sync_url_to_params(&mut tab.request);
            }
            ActiveInputTarget::ParamKey(idx) => {
                if let Some(p) = tab.request.params.get_mut(idx) {
                    apply_str_op(&mut p.key, op);
                    tab.mark_dirty(true);
                    Self::sync_params_to_url(&mut tab.request);
                }
            }
            ActiveInputTarget::ParamValue(idx) => {
                if let Some(p) = tab.request.params.get_mut(idx) {
                    apply_str_op(&mut p.value, op);
                    tab.mark_dirty(true);
                    Self::sync_params_to_url(&mut tab.request);
                }
            }
            ActiveInputTarget::PathParamKey(idx) => {
                if let Some(p) = tab.request.path_params.get_mut(idx) {
                    let old_key = p.key.clone();
                    apply_str_op(&mut p.key, op);
                    let new_key = p.key.clone();
                    tab.mark_dirty(true);
                    tab.request.url = aura_core::path_params::rename_path_param_in_url(
                        &tab.request.url,
                        &old_key,
                        &new_key,
                    );
                }
            }
            ActiveInputTarget::PathParamValue(idx) => {
                if let Some(p) = tab.request.path_params.get_mut(idx) {
                    apply_str_op(&mut p.value, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::HeaderKey(idx) => {
                if let Some(h) = tab.request.headers.get_mut(idx) {
                    apply_str_op(&mut h.key, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::HeaderValue(idx) => {
                if let Some(h) = tab.request.headers.get_mut(idx) {
                    apply_str_op(&mut h.value, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AssertExpr(idx) => {
                if let Some(a) = tab.request.scripts.assertions.get_mut(idx) {
                    apply_str_op(&mut a.expression, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AssertExpected(idx) => {
                if let Some(a) = tab.request.scripts.assertions.get_mut(idx) {
                    apply_str_op(&mut a.expected, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::ExtractorVar(idx) => {
                if let Some(e) = tab.request.extractors.get_mut(idx) {
                    apply_str_op(&mut e.variable, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::ExtractorExpr(idx) => {
                if let Some(e) = tab.request.extractors.get_mut(idx) {
                    apply_str_op(&mut e.expression, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::FormParamKey(idx) => {
                if let aura_core::model::BodyType::FormUrlEncoded(items) = &mut tab.request.body {
                    if let Some(item) = items.get_mut(idx) {
                        apply_str_op(&mut item.key, op);
                        tab.mark_dirty(true);
                    }
                }
            }
            ActiveInputTarget::FormParamValue(idx) => {
                if let aura_core::model::BodyType::FormUrlEncoded(items) = &mut tab.request.body {
                    if let Some(item) = items.get_mut(idx) {
                        apply_str_op(&mut item.value, op);
                        tab.mark_dirty(true);
                    }
                }
            }
            ActiveInputTarget::AuthBearerToken => {
                if !matches!(
                    tab.request.auth,
                    aura_core::model::AuthConfig::Bearer { .. }
                ) {
                    if matches!(op, FieldOp::PopChar) {
                        return;
                    }
                    tab.request.auth = aura_core::model::AuthConfig::Bearer {
                        token: String::new(),
                    };
                }
                if let aura_core::model::AuthConfig::Bearer { token } = &mut tab.request.auth {
                    apply_str_op(token, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AuthBasicUsername => {
                if !matches!(tab.request.auth, aura_core::model::AuthConfig::Basic { .. }) {
                    if matches!(op, FieldOp::PopChar) {
                        return;
                    }
                    tab.request.auth = aura_core::model::AuthConfig::Basic {
                        username: String::new(),
                        password: String::new(),
                    };
                }
                if let aura_core::model::AuthConfig::Basic { username, .. } = &mut tab.request.auth
                {
                    apply_str_op(username, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AuthBasicPassword => {
                if !matches!(tab.request.auth, aura_core::model::AuthConfig::Basic { .. }) {
                    if matches!(op, FieldOp::PopChar) {
                        return;
                    }
                    tab.request.auth = aura_core::model::AuthConfig::Basic {
                        username: String::new(),
                        password: String::new(),
                    };
                }
                if let aura_core::model::AuthConfig::Basic { password, .. } = &mut tab.request.auth
                {
                    apply_str_op(password, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AuthApiKeyName => {
                if !matches!(
                    tab.request.auth,
                    aura_core::model::AuthConfig::ApiKey { .. }
                ) {
                    if matches!(op, FieldOp::PopChar) {
                        return;
                    }
                    tab.request.auth = aura_core::model::AuthConfig::ApiKey {
                        key: String::new(),
                        value: String::new(),
                        in_header: true,
                    };
                }
                if let aura_core::model::AuthConfig::ApiKey { key, .. } = &mut tab.request.auth {
                    apply_str_op(key, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AuthApiKeyValue => {
                if !matches!(
                    tab.request.auth,
                    aura_core::model::AuthConfig::ApiKey { .. }
                ) {
                    if matches!(op, FieldOp::PopChar) {
                        return;
                    }
                    tab.request.auth = aura_core::model::AuthConfig::ApiKey {
                        key: String::new(),
                        value: String::new(),
                        in_header: true,
                    };
                }
                if let aura_core::model::AuthConfig::ApiKey { value, .. } = &mut tab.request.auth {
                    apply_str_op(value, op);
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AuthAwsField(field_idx) => {
                if let aura_core::model::AuthConfig::AwsSigV4 {
                    profile,
                    credentials_path,
                    access_key,
                    secret_key,
                    region,
                    service,
                    session_token,
                    ..
                } = &mut tab.request.auth
                {
                    let is_set_str = matches!(op, FieldOp::SetStr(_));
                    match field_idx {
                        0 => apply_str_op(access_key, op),
                        1 => apply_str_op(secret_key, op),
                        2 => apply_str_op(region, op),
                        3 => apply_str_op(service, op),
                        5 => apply_str_op(profile, op),
                        6 => apply_opt_str_op(credentials_path, op, is_set_str),
                        _ => apply_opt_str_op(session_token, op, is_set_str),
                    }
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AuthOAuth2Field(field_idx) => {
                if super::security_actions::edit_oauth2_field(&mut tab.request.auth, field_idx, op)
                {
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::AuthSchemeField(field_idx) => {
                if super::security_actions::edit_auth_scheme_field(
                    &mut tab.request.auth,
                    field_idx,
                    op,
                ) {
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::SettingCertField(field_idx) => {
                super::security_actions::edit_request_cert_field(
                    &mut tab.request.settings.client_cert,
                    field_idx,
                    op,
                );
                tab.mark_dirty(true);
            }
            ActiveInputTarget::SettingProxyField(field_idx) => {
                super::network_actions::edit_request_proxy_field(
                    &mut tab.request.settings.proxy,
                    field_idx,
                    op,
                );
                tab.mark_dirty(true);
            }
            ActiveInputTarget::BodyText => {
                match &mut tab.request.body {
                    aura_core::model::BodyType::Json(s)
                    | aura_core::model::BodyType::Xml(s)
                    | aura_core::model::BodyType::Text(s) => apply_str_op(s, op),
                    aura_core::model::BodyType::Raw { content, .. } => apply_str_op(content, op),
                    _ => {
                        if !matches!(op, FieldOp::PopChar) {
                            let mut s = String::new();
                            apply_str_op(&mut s, op);
                            tab.request.body = aura_core::model::BodyType::Json(s);
                        }
                    }
                }
                tab.mark_dirty(true);
            }
            ActiveInputTarget::PreRequestScript => {
                apply_str_op(&mut tab.request.scripts.pre_request, op);
                tab.mark_dirty(true);
            }
            ActiveInputTarget::PostResponseScript => {
                apply_str_op(&mut tab.request.scripts.post_response, op);
                tab.mark_dirty(true);
            }
            ActiveInputTarget::TestScript => {
                apply_str_op(&mut tab.request.scripts.tests, op);
                tab.mark_dirty(true);
            }
            ActiveInputTarget::SpecText => {
                tab.ensure_spec_buffer();
                let mut curr = tab.spec_buffer.clone().unwrap_or_default();
                apply_str_op(&mut curr, op);
                tab.update_spec_buffer(curr);
            }
            ActiveInputTarget::VariableKey(idx) => {
                if let Some((k, _, _)) = tab.variable_rows.get_mut(idx) {
                    apply_str_op(k, op);
                    tab.sync_variables_from_rows();
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::VariableValue(idx) => {
                if let Some((_, v, _)) = tab.variable_rows.get_mut(idx) {
                    apply_str_op(v, op);
                    tab.sync_variables_from_rows();
                    tab.mark_dirty(true);
                }
            }
            ActiveInputTarget::SettingTimeout | ActiveInputTarget::SettingMaxRedirects => {}
        }
    }
}
