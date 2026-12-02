//! RequestEditor View: Modal-free sub-tabs (Params, Headers, Auth, Body, Scripts, Tests, Settings) and content panels.

use crate::app_state::{ActiveInputTarget, ScriptSubTab};
use crate::input_registry::InputRegistry;
use crate::stores::EditorTab;
use aura_core::graphql::GraphQLSchema;
use aura_core::grpc::ProtoSchema;
use aura_core::model::{AuraRequest, HttpMethod, ParentScopeConfig, SettingSource, TestAssertion};
use aura_core::templating::TemplateContext;
use gpui::*;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme as _, Selectable};

mod actions;
mod assertions_panel;
mod auth_cloud_panel;
mod auth_oauth2_panel;
mod auth_panel;
mod auth_schemes_panel;
mod body_panel;
mod extractors_panel;
mod form_body_panel;
mod graphql_panel;
mod grpc_panel;
mod headers_panel;
mod helpers;
mod panel_dispatch;
mod params_panel;
mod protocol_panel;
mod reference_panel;
mod scripts_panel;
mod settings_panel;
mod settings_security_panel;
mod spec_panel;
mod tests_panel;
mod variables_panel;
mod variables_scope_panel;

pub use actions::RequestEditorAction;

pub struct RequestEditorView;

impl RequestEditorView {
    pub const fn available_tabs() -> &'static [EditorTab] {
        &[
            EditorTab::Params,
            EditorTab::Headers,
            EditorTab::Auth,
            EditorTab::Body,
            EditorTab::Variables,
            EditorTab::Scripts,
            EditorTab::Tests,
            EditorTab::Settings,
            EditorTab::Spec,
        ]
    }

    pub const fn scope_tabs() -> &'static [EditorTab] {
        &[
            EditorTab::Headers,
            EditorTab::Auth,
            EditorTab::Variables,
            EditorTab::Scripts,
            EditorTab::Tests,
            EditorTab::Settings,
        ]
    }

    pub fn tab_title(tab: EditorTab) -> &'static str {
        match tab {
            EditorTab::Params => "Params",
            EditorTab::Headers => "Headers",
            EditorTab::Auth => "Auth",
            EditorTab::Body => "Body",
            EditorTab::Variables => "Variables",
            EditorTab::Scripts => "Scripts",
            EditorTab::Tests => "Tests",
            EditorTab::Settings => "Settings",
            EditorTab::Spec => "Spec",
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render<V: 'static>(
        _split_ratio: f32,
        _is_horizontal: bool,
        _active_title: &str,
        _active_method: HttpMethod,
        active_tab: EditorTab,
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
        let border_color = cx.theme().border;
        let bg_surface = cx.theme().tab_bar;
        let canvas_bg = cx.theme().background;

        let headers_count = request
            .map(|r| r.headers.iter().filter(|h| h.enabled).count())
            .unwrap_or(0);
        let params_count = request
            .map(|r| r.params.iter().filter(|p| p.enabled).count())
            .unwrap_or(0);
        let body_name = request.map(|r| r.body.type_name()).unwrap_or("None");
        let auth_name = request.map(|r| r.auth.type_name()).unwrap_or("Inherit");
        let vars_count = variable_rows.len();

        div()
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .bg(canvas_bg)
            .border_r_1()
            .border_color(border_color)
            // Tabs Bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .px_3()
                    .py_1()
                    .bg(bg_surface)
                    .border_b_1()
                    .border_color(border_color)
                    .child({
                        let mut bar = TabBar::new("request-editor-tabs");
                        let tabs = if is_scope_tab {
                            Self::scope_tabs()
                        } else {
                            Self::available_tabs()
                        };
                        for tab in tabs.iter().copied() {
                            let is_active = tab == active_tab;
                            let badge = match tab {
                                EditorTab::Headers if headers_count > 0 => {
                                    Some(format!(" ({headers_count})"))
                                }
                                EditorTab::Params if params_count > 0 => {
                                    Some(format!(" ({params_count})"))
                                }
                                EditorTab::Body if body_name != "None" => {
                                    Some(format!(" ({body_name})"))
                                }
                                EditorTab::Auth
                                    if auth_name != "Inherit" && auth_name != "None" =>
                                {
                                    Some(format!(" ({auth_name})"))
                                }
                                EditorTab::Variables if vars_count > 0 => {
                                    Some(format!(" ({vars_count})"))
                                }
                                _ => None,
                            };
                            let label =
                                format!("{}{}", Self::tab_title(tab), badge.unwrap_or_default());
                            let item =
                                Tab::new()
                                    .label(label)
                                    .selected(is_active)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::SelectTab(tab),
                                            window,
                                            cx,
                                        );
                                    }));
                            bar = bar.child(item);
                        }
                        bar
                    }),
            )
            // Content Panel
            .child({
                let is_full_height_body = matches!(
                    request.map(|r| (r.protocol, &r.body)),
                    Some((
                        aura_core::model::RequestProtocol::Http,
                        aura_core::model::BodyType::Json(_)
                            | aura_core::model::BodyType::Xml(_)
                            | aura_core::model::BodyType::Text(_)
                            | aura_core::model::BodyType::Raw { .. }
                    ))
                );
                let is_full_height_panel = matches!(
                    active_tab,
                    EditorTab::Scripts | EditorTab::Tests | EditorTab::Spec
                ) || (active_tab == EditorTab::Body
                    && is_full_height_body);

                let content = Self::render_panel_content(
                    active_tab,
                    request,
                    variable_rows,
                    template_ctx,
                    resolved_settings,
                    is_scope_tab,
                    inherited_scopes,
                    setting_timeout_error,
                    setting_max_redirects_error,
                    active_input,
                    inputs,
                    script_sub_tab,
                    show_script_reference,
                    reference_category,
                    test_assertions,
                    spec_buffer,
                    spec_error,
                    is_body_format_dropdown_open,
                    graphql_schema,
                    is_graphql_introspecting,
                    show_graphql_schema,
                    grpc_schema,
                    is_ws_connected,
                    ws_composer_text,
                    cx,
                    on_action,
                );

                if is_full_height_panel {
                    div()
                        .id("editor-panel-flex")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .p_4()
                        .child(content)
                        .into_any_element()
                } else {
                    div()
                        .id("editor-panel-scroll")
                        .flex_1()
                        .min_h_0()
                        .p_4()
                        .overflow_y_scrollbar()
                        .child(content)
                        .into_any_element()
                }
            })
    }
}
