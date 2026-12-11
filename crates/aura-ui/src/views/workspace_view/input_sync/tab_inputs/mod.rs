mod auth;
mod protocols_response;
mod settings_scripts;

use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use aura_core::model::BodyType;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_active_tab_inputs(
        &self,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.state.tabs.get(self.state.active_tab_index).cloned() else {
            return;
        };

        inputs.set_editor_context(crate::editor_support::EditorContextData {
            variables: tab.variable_rows.clone(),
            query_params: tab
                .request
                .params
                .iter()
                .map(|p| (p.key.clone(), p.value.clone(), p.enabled))
                .collect(),
            headers: tab
                .request
                .headers
                .iter()
                .map(|h| (h.key.clone(), h.value.clone(), h.enabled))
                .collect(),
            graphql_schema: self.state.graphql_schemas.get(&tab.id).cloned(),
            ..Default::default()
        });

        for (idx, a) in tab.request.scripts.assertions.iter().enumerate() {
            inputs.ensure_input(
                InputKey::AssertExpr(idx),
                &a.expression,
                "res.status / res.body.id / res.duration_ms",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::AssertExpected(idx),
                &a.expected,
                "200 / \"value\"",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        for (idx, ext) in tab.request.extractors.iter().enumerate() {
            inputs.ensure_input(
                InputKey::ExtractorVar(idx),
                &ext.variable,
                "var_name",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::ExtractorExpr(idx),
                &ext.expression,
                "$.data.token / regex / header",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        for (idx, p) in tab.request.path_params.iter().enumerate() {
            inputs.ensure_input(
                InputKey::PathParamKey(idx),
                &p.key,
                "Path Key",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::PathParamValue(idx),
                &p.value,
                "Value",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        for (idx, p) in tab.request.params.iter().enumerate() {
            inputs.ensure_input(
                InputKey::ParamKey(idx),
                &p.key,
                "Key",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::ParamValue(idx),
                &p.value,
                "Value",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        for (idx, h) in tab.request.headers.iter().enumerate() {
            inputs.ensure_input(
                InputKey::HeaderKey(idx),
                &h.key,
                "Header Name",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::HeaderValue(idx),
                &h.value,
                "Header Value",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        for (idx, (k, v, _)) in tab.variable_rows.iter().enumerate() {
            inputs.ensure_input(
                InputKey::VariableKey(idx),
                k,
                "Variable Name",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::VariableValue(idx),
                v,
                "Variable Value",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }

        let (resolved_settings, _) = self.state.resolve_active_request_settings();
        let timeout_str = self
            .state
            .setting_timeout_draft
            .clone()
            .unwrap_or_else(|| resolved_settings.timeout_ms.to_string());
        inputs.ensure_input(
            InputKey::SettingTimeout,
            &timeout_str,
            "30000",
            false,
            window,
            cx,
            Self::handle_input_event,
        );

        let max_redirects_str = self
            .state
            .setting_max_redirects_draft
            .clone()
            .unwrap_or_else(|| resolved_settings.max_redirects.to_string());
        inputs.ensure_input(
            InputKey::SettingMaxRedirects,
            &max_redirects_str,
            "10",
            false,
            window,
            cx,
            Self::handle_input_event,
        );

        match &tab.request.body {
            BodyType::Json(s) => {
                inputs.ensure_editor(
                    InputKey::BodyText,
                    s,
                    "// Click or type to edit JSON body...",
                    "json",
                    window,
                    cx,
                    Self::handle_editor_event,
                );
            }
            BodyType::Xml(s) => {
                inputs.ensure_editor(
                    InputKey::BodyText,
                    s,
                    "<!-- Click or type to edit XML body... -->",
                    "html",
                    window,
                    cx,
                    Self::handle_editor_event,
                );
            }
            BodyType::Text(s) => {
                inputs.ensure_editor(
                    InputKey::BodyText,
                    s,
                    "// Click or type to edit request body...",
                    "plaintext",
                    window,
                    cx,
                    Self::handle_editor_event,
                );
            }
            BodyType::Raw { content, .. } => {
                inputs.ensure_editor(
                    InputKey::BodyText,
                    content,
                    "// Click or type to edit raw body...",
                    "plaintext",
                    window,
                    cx,
                    Self::handle_editor_event,
                );
            }
            BodyType::GraphQL { query, variables } => {
                inputs.ensure_editor(
                    InputKey::GraphQLQuery,
                    query,
                    "query {\n  \n}",
                    "plaintext",
                    window,
                    cx,
                    Self::handle_editor_event,
                );
                inputs.ensure_editor(
                    InputKey::GraphQLVariables,
                    variables,
                    "{}",
                    "json",
                    window,
                    cx,
                    Self::handle_editor_event,
                );
            }
            BodyType::FormUrlEncoded(items) => {
                for (idx, item) in items.iter().enumerate() {
                    inputs.ensure_input(
                        InputKey::FormParamKey(idx),
                        &item.key,
                        "Field Key",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                    inputs.ensure_input(
                        InputKey::FormParamValue(idx),
                        &item.value,
                        "Field Value",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                }
            }
            BodyType::Form(map) => {
                for (idx, (k, v)) in map.iter().enumerate() {
                    inputs.ensure_input(
                        InputKey::FormParamKey(idx),
                        k,
                        "Field Key",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                    inputs.ensure_input(
                        InputKey::FormParamValue(idx),
                        v,
                        "Field Value",
                        false,
                        window,
                        cx,
                        Self::handle_input_event,
                    );
                }
            }
            _ => {}
        }

        self.sync_active_tab_auth_inputs(&tab, inputs, window, cx);
        self.sync_active_tab_settings_and_scripts_inputs(&tab, inputs, window, cx);
        self.sync_active_tab_protocol_and_response_inputs(&tab, inputs, window, cx);
    }
}
