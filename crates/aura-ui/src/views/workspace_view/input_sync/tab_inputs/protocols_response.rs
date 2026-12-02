use crate::input_registry::InputKey;
use crate::stores::WorkspaceTab;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_active_tab_protocol_and_response_inputs(
        &self,
        tab: &WorkspaceTab,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Protocol-specific controls (WebSocket, gRPC, SOAP)
        inputs.ensure_editor(
            InputKey::WsMessageInput,
            &self.state.ws_composer_text,
            "{\"event\": \"ping\"}",
            "json",
            window,
            cx,
            Self::handle_editor_event,
        );
        inputs.ensure_input(
            InputKey::WsTemplateName,
            &self.state.ws_template_name,
            "Template name...",
            false,
            window,
            cx,
            Self::handle_input_event,
        );
        let grpc_svc = tab
            .request
            .grpc
            .as_ref()
            .map(|g| g.service.as_str())
            .unwrap_or("");
        let grpc_mth = tab
            .request
            .grpc
            .as_ref()
            .map(|g| g.method.as_str())
            .unwrap_or("");
        let grpc_payload = tab
            .request
            .grpc
            .as_ref()
            .map(|g| g.payload.as_str())
            .unwrap_or("{}");
        inputs.ensure_input(
            InputKey::GrpcService,
            grpc_svc,
            "e.g. helloworld.Greeter",
            false,
            window,
            cx,
            Self::handle_input_event,
        );
        inputs.ensure_input(
            InputKey::GrpcMethod,
            grpc_mth,
            "e.g. SayHello",
            false,
            window,
            cx,
            Self::handle_input_event,
        );
        inputs.ensure_editor(
            InputKey::GrpcPayload,
            grpc_payload,
            "{\"name\": \"Aura\"}",
            "json",
            window,
            cx,
            Self::handle_editor_event,
        );
        inputs.ensure_input(
            InputKey::SoapOperation,
            &self.state.soap_operation,
            "Operation name",
            false,
            window,
            cx,
            Self::handle_input_event,
        );
        inputs.ensure_input(
            InputKey::SoapNamespace,
            &self.state.soap_namespace,
            "http://tempuri.org/",
            false,
            window,
            cx,
            Self::handle_input_event,
        );
        inputs.ensure_input(
            InputKey::SoapAction,
            &self.state.soap_action,
            "SOAPAction URI (optional)",
            false,
            window,
            cx,
            Self::handle_input_event,
        );

        if let Some(ref resp) = tab.response {
            let content_type = resp
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                .map(|(_, v)| v.as_str());
            let detected_lang =
                crate::services::FormatService::detect_language(&resp.body, content_type);
            let effective_lang = self
                .state
                .response_language_override
                .unwrap_or(detected_lang);
            let body_formatted = crate::services::FormatService::format_response_body(
                &resp.body,
                effective_lang,
                self.state.active_body_mode,
            );
            let body_display = if body_formatted.is_empty() {
                "// Response body is empty".to_string()
            } else {
                body_formatted
            };
            inputs.ensure_readonly_editor(
                InputKey::ResponseBody,
                &body_display,
                "",
                effective_lang.tree_sitter_language(),
                self.state.response_soft_wrap,
                window,
                cx,
            );

            let mut raw_http = format!("HTTP/1.1 {} {}\n", resp.status, resp.status_text);
            let mut header_entries: Vec<_> = resp.headers.iter().collect();
            header_entries.sort_by_key(|(k, _)| (*k).clone());
            for (k, v) in header_entries {
                raw_http.push_str(&format!("{}: {}\n", k, v));
            }
            raw_http.push('\n');
            raw_http.push_str(&resp.body);
            inputs.ensure_readonly_editor(
                InputKey::ResponseRaw,
                &raw_http,
                "",
                "text",
                self.state.response_soft_wrap,
                window,
                cx,
            );

            let tests_text = crate::views::ResponsePaneView::format_tests_text(resp);
            inputs.ensure_readonly_editor(
                InputKey::ResponseTests,
                &tests_text,
                "",
                "text",
                self.state.response_soft_wrap,
                window,
                cx,
            );

            let console_text = crate::views::ResponsePaneView::format_console_text(resp);
            inputs.ensure_readonly_editor(
                InputKey::ResponseConsole,
                &console_text,
                "",
                "text",
                self.state.response_soft_wrap,
                window,
                cx,
            );

            inputs.ensure_input(
                InputKey::ResponseTableSearch,
                &self.state.response_table_search,
                "Filter rows...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }
    }
}
