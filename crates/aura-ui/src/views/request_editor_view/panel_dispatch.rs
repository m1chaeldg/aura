use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::{ActiveInputTarget, ScriptSubTab};
use crate::input_registry::InputRegistry;
use crate::stores::EditorTab;
use aura_core::graphql::GraphQLSchema;
use aura_core::grpc::ProtoSchema;
use aura_core::model::{AuraRequest, ParentScopeConfig, SettingSource, TestAssertion};
use aura_core::templating::TemplateContext;
use gpui::*;
use gpui_kit::component::ActiveTheme as _;

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_panel_content<V: 'static>(
        tab: EditorTab,
        request: Option<&AuraRequest>,
        variable_rows: &[(String, String, bool)],
        template_ctx: &TemplateContext,
        resolved_settings: (
            &aura_core::model::ResolvedRequestSettings,
            &aura_core::model::ResolvedSettingSources,
        ),
        is_scope_tab: bool,
        inherited_scopes: &[(SettingSource, &ParentScopeConfig)],
        setting_timeout_error: Option<&str>,
        setting_max_redirects_error: Option<&str>,
        active_input: Option<&ActiveInputTarget>,
        inputs: &InputRegistry,
        script_sub_tab: ScriptSubTab,
        show_script_reference: bool,
        reference_category: Option<&str>,
        test_assertions: Option<&[TestAssertion]>,
        spec_buffer: Option<&str>,
        spec_error: Option<&str>,
        is_body_format_dropdown_open: bool,
        graphql_schema: Option<&GraphQLSchema>,
        is_graphql_introspecting: bool,
        show_graphql_schema: bool,
        grpc_schema: Option<&ProtoSchema>,
        is_ws_connected: bool,
        ws_composer_text: &str,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> impl IntoElement {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let normal = cx.theme().foreground;

        match tab {
            EditorTab::Headers => Self::render_headers_panel(
                request,
                inherited_scopes,
                active_input,
                inputs,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Params => Self::render_params_panel(
                request,
                active_input,
                inputs,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Body => Self::render_body_panel(
                request,
                active_input,
                inputs,
                is_body_format_dropdown_open,
                graphql_schema,
                is_graphql_introspecting,
                show_graphql_schema,
                grpc_schema,
                is_ws_connected,
                ws_composer_text,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Auth => Self::render_auth_panel(
                request,
                inherited_scopes,
                active_input,
                inputs,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Variables => Self::render_variables_panel(
                variable_rows,
                inherited_scopes,
                template_ctx,
                active_input,
                inputs,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Scripts => Self::render_scripts_panel(
                request,
                inherited_scopes,
                variable_rows,
                template_ctx,
                active_input,
                inputs,
                script_sub_tab,
                show_script_reference,
                reference_category,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Tests => Self::render_tests_panel(
                request,
                inherited_scopes,
                is_scope_tab,
                variable_rows,
                template_ctx,
                active_input,
                inputs,
                test_assertions,
                show_script_reference,
                reference_category,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Settings => Self::render_settings_panel(
                request,
                is_scope_tab,
                resolved_settings.0,
                resolved_settings.1,
                setting_timeout_error,
                setting_max_redirects_error,
                active_input,
                inputs,
                border,
                muted,
                normal,
                cx,
                on_action,
            ),
            EditorTab::Spec => {
                let default_spec;
                let content = if let Some(buf) = spec_buffer {
                    buf
                } else if let Some(r) = request {
                    default_spec = aura_parser::request_to_spec(r);
                    &default_spec
                } else {
                    ""
                };
                Self::render_spec_panel(
                    content,
                    spec_error,
                    request,
                    variable_rows,
                    template_ctx,
                    show_script_reference,
                    reference_category,
                    active_input,
                    inputs,
                    border,
                    muted,
                    normal,
                    cx,
                    on_action,
                )
            }
        }
    }
}
