//! RequestEditor View: Modal-free sub-tabs (Params, Headers, Auth, Body, Scripts, Tests, Settings) and content panels.

use crate::app_state::{ActiveInputTarget, ScriptSubTab};
use crate::input_registry::{InputKey, InputRegistry};
use crate::stores::EditorTab;
use crate::templating_ui::render_template_token;
use crate::theme::icon;
use aura_core::graphql::GraphQLSchema;
use aura_core::grpc::ProtoSchema;
use aura_core::model::{AuraRequest, HttpMethod, ParentScopeConfig, SettingSource, TestAssertion};
use aura_core::soap::SoapVersion;
use aura_core::templating::TemplateContext;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::{Editor, EditorState, Input, InputState};
use gpui_kit::component::resizable::{resizable_panel, v_resizable};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Selectable, Sizable};

mod auth_panel;
mod auth_schemes_panel;
mod body_panel;
mod extractors_panel;
mod form_body_panel;
mod graphql_panel;
mod headers_panel;
mod params_panel;
mod protocol_panel;
mod reference_panel;
mod scripts_panel;
mod settings_panel;
mod spec_panel;
mod tests_panel;
mod variables_panel;
#[derive(Debug, Clone)]
pub enum RequestEditorAction {
    SelectTab(EditorTab),
    // Headers
    ToggleHeader(usize),
    RemoveHeader(usize),
    OpenAddHeader,
    OpenEditHeader(usize),
    AddHeaderDirect,
    FocusHeaderKey(usize),
    FocusHeaderVal(usize),
    AddPresetHeader(&'static str, &'static str),
    // Params
    ToggleParam(usize),
    RemoveParam(usize),
    OpenAddParam,
    OpenEditParam(usize),
    AddParamDirect,
    FocusParamKey(usize),
    FocusParamVal(usize),
    // Body
    SetBodyType(&'static str),
    ToggleBodyFormatDropdown,
    DismissBodyFormatDropdown,
    OpenEditBody,
    FocusBody,
    FormatJsonBody,
    ClearBody,
    OpenAddFormParam,
    AddFormParamDirect,
    FocusFormParamKey(usize),
    FocusFormParamVal(usize),
    ToggleFormParam(usize),
    RemoveFormParam(usize),
    OpenAddMultipart,
    AddMultipartDirect,
    RemoveMultipart(usize),
    // Auth
    SetAuthType(&'static str),
    OpenEditAuth,
    FocusAuthField(ActiveInputTarget),
    ToggleApiKeyPlacement(bool),
    ToggleAwsUseProfile(bool),
    SetOAuth2GrantType(&'static str),
    ToggleOAuth2Pkce,
    ToggleOAuth2AutoRefresh,
    StartOAuth2Flow,
    SetOAuth1SigMethod(&'static str),
    ToggleOAuth1Query,
    SetHawkAlgorithm(&'static str),
    ToggleWsseDigest,
    // Security Vaults & mTLS
    ToggleRequestCertEnabled,
    OpenSecurityVaultModal,
    // Proxy
    ToggleRequestProxyEnabled,
    SetRequestProxyProtocol(aura_core::model::ProxyProtocol),
    ToggleRequestProxyAuth,
    OpenGlobalProxyModal,
    // Scripts
    SelectScriptSubTab(ScriptSubTab),
    FocusScript(ScriptSubTab),
    InsertScriptSnippet(bool, &'static str),
    TogglePreRequestEnabled,
    TogglePostResponseEnabled,
    // Tests
    FocusTests,
    InsertTestSnippet(&'static str),
    RunTests,
    ToggleTestsEnabled,
    // Declarative Assertions
    AddAssertion,
    ToggleAssertion(usize),
    RemoveAssertion(usize),
    CycleAssertionOperator(usize),
    AddPresetAssertion(
        &'static str,
        aura_core::assertions::AssertOperator,
        &'static str,
    ),
    // Native Extractors
    AddExtractor,
    ToggleExtractor(usize),
    RemoveExtractor(usize),
    CycleExtractorType(usize),
    // Variables
    AddVariableDirect,
    ToggleVariable(usize),
    RemoveVariable(usize),
    // Settings
    ToggleSettingFollowRedirects,
    ToggleSettingVerifySsl,
    ToggleSettingInheritAuth,
    ResetSettingTimeout,
    ResetSettingMaxRedirects,
    ResetSettingFollowRedirects,
    ResetSettingVerifySsl,
    // Spec
    FocusSpec,
    FormatSpec,
    CopySpec,
    PasteSpec,
    RevertSpec,
    // Code Editor Intelligence (Search, Autocomplete, Reference)
    SearchInEditor(InputKey),
    TriggerAutocomplete(InputKey),
    ToggleScriptReference,
    SetReferenceCategory(Option<String>),
    InsertDynamicSnippet(InputKey, String),
    // Protocols: GraphQL, WebSocket, gRPC, SOAP/WSDL
    IntrospectGraphQLSchema,
    ToggleGraphQLSchema,
    InsertGraphQLField(String),
    ToggleWsConnection,
    SendWsMessage,
    SaveWsTemplate,
    LoadWsTemplate(String),
    DeleteWsTemplate(String),
    LoadProtoFile,
    ReflectGrpcServices,
    SelectGrpcService(String),
    SelectGrpcMethod(String),
    GenerateGrpcSample,
    WrapSoapEnvelope(SoapVersion),
    OpenWsdlImport,
}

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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_inline_input(
        id: impl Into<ElementId>,
        input: Option<&Entity<InputState>>,
        fallback: &str,
        _is_focused: bool,
        mask_toggle: bool,
        bg: Hsla,
        border: Hsla,
        text_color: Hsla,
    ) -> AnyElement {
        if let Some(state) = input {
            let mut inp = Input::new(state)
                .id(id)
                .xsmall()
                .flex_1()
                .w_full()
                .token(render_template_token);
            if mask_toggle {
                inp = inp.mask_toggle();
            }
            div().flex_1().child(inp).into_any_element()
        } else {
            div()
                .id(id)
                .flex_1()
                .px_2()
                .py_0p5()
                .rounded_sm()
                .bg(bg)
                .border_1()
                .border_color(border)
                .text_xs()
                .text_color(text_color)
                .truncate()
                .child(fallback.to_string())
                .into_any_element()
        }
    }

    pub(super) fn render_inline_editor_flex(
        id: impl Into<ElementId>,
        editor: Option<&Entity<EditorState>>,
        fallback: &str,
        min_height: Pixels,
        _is_focused: bool,
        border: Hsla,
        text_color: Hsla,
    ) -> AnyElement {
        if let Some(state) = editor {
            div()
                .flex_1()
                .min_h(min_height)
                .w_full()
                .child(Editor::new(state).size_full().text_xs())
                .into_any_element()
        } else {
            div()
                .id(id)
                .flex_1()
                .p_2()
                .rounded_md()
                .border_1()
                .border_color(border)
                .min_h(min_height)
                .font_family("monospace")
                .text_xs()
                .text_color(text_color)
                .child(fallback.to_string())
                .into_any_element()
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_editor_with_reference_split<V: 'static>(
        split_id: &'static str,
        editor_id: &'static str,
        target_key: InputKey,
        editor: Option<&Entity<EditorState>>,
        fallback: &str,
        is_focused: bool,
        show_reference: bool,
        is_spec: bool,
        include_response: bool,
        request: Option<&AuraRequest>,
        variable_rows: &[(String, String, bool)],
        template_ctx: &TemplateContext,
        reference_category: Option<&str>,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> AnyElement {
        if !show_reference {
            return Self::render_inline_editor_flex(
                editor_id,
                editor,
                fallback,
                px(240.0),
                is_focused,
                border,
                normal,
            );
        }

        let editor_pane = v_flex()
            .size_full()
            .min_h_0()
            .child(Self::render_inline_editor_flex(
                editor_id,
                editor,
                fallback,
                px(120.0),
                is_focused,
                border,
                normal,
            ));

        let reference_pane = div()
            .id((split_id, 1usize))
            .size_full()
            .min_h_0()
            .overflow_y_scrollbar()
            .child(Self::render_reference_panel(
                target_key,
                is_spec,
                include_response,
                request,
                variable_rows,
                template_ctx,
                reference_category,
                border,
                muted,
                normal,
                cx,
                on_action,
            ));

        div()
            .flex_1()
            .min_h(px(340.0))
            .w_full()
            .child(
                v_resizable(split_id)
                    .child(
                        resizable_panel()
                            .size_range(px(140.)..Pixels::MAX)
                            .child(editor_pane),
                    )
                    .child(
                        resizable_panel()
                            .size_range(px(140.)..Pixels::MAX)
                            .child(reference_pane),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_editor_tools<V: 'static>(
        target_key: InputKey,
        show_reference: bool,
        _muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let search_key = target_key.clone();
        let complete_key = target_key;
        h_flex()
            .gap_1p5()
            .child(
                Button::new("editor-find-btn")
                    .icon(icon(IconName::Search))
                    .label("Find (Ctrl+F)")
                    .xsmall()
                    .outline()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_action(
                            this,
                            RequestEditorAction::SearchInEditor(search_key.clone()),
                            window,
                            cx,
                        );
                    })),
            )
            .child(
                Button::new("editor-complete-btn")
                    .icon(icon(IconName::Sparkles))
                    .label("Complete (Ctrl+Space)")
                    .xsmall()
                    .outline()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_action(
                            this,
                            RequestEditorAction::TriggerAutocomplete(complete_key.clone()),
                            window,
                            cx,
                        );
                    })),
            )
            .child({
                let btn = Button::new("editor-reference-btn")
                    .icon(icon(IconName::BookOpen))
                    .label("Reference & Vars")
                    .xsmall()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_action(this, RequestEditorAction::ToggleScriptReference, window, cx);
                    }));
                if show_reference {
                    btn.primary()
                } else {
                    btn.outline()
                }
            })
    }

    pub(super) fn render_scope_source_tag(source: &SettingSource) -> Tag {
        match source {
            SettingSource::Collection(name) => Tag::info().xsmall().child(format!("COL: {name}")),
            SettingSource::Folder(name) => Tag::warning().xsmall().child(format!("DIR: {name}")),
            SettingSource::Request => Tag::secondary().xsmall().child("Request"),
            SettingSource::Global => Tag::secondary().xsmall().child("Global"),
        }
    }

    pub(super) fn render_inherited_container(
        title: &str,
        count_label: String,
        rows: Vec<AnyElement>,
        border: Hsla,
        normal: Hsla,
        cx: &App,
    ) -> Div {
        let surface = crate::theme::subtle_surface(cx);
        let radius = cx.theme().radius;
        v_flex()
            .gap_2()
            .p_3()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(normal)
                            .child(title.to_string()),
                    )
                    .child(Tag::secondary().xsmall().child(count_label)),
            )
            .child(v_flex().gap_1().children(rows))
    }

    #[allow(clippy::too_many_arguments)]
    fn render_panel_content<V: 'static>(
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

    // =========================================================================
    // Headers Panel (Modal-Free Interactive Key-Value Grid)
    // =========================================================================
}
