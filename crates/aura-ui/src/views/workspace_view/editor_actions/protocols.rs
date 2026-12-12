use crate::views::workspace_view::AuraWorkspaceView;
use crate::views::RequestEditorAction;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn handle_protocol_editor_action(
        &mut self,
        action: RequestEditorAction,
        cx: &mut Context<Self>,
    ) {
        match action {
            RequestEditorAction::IntrospectGraphQLSchema => {
                let Some(tab) = self.state.active_tab().cloned() else {
                    return;
                };
                if self.state.is_graphql_introspecting {
                    return;
                }
                self.state.is_graphql_introspecting = true;
                self.state.status_message = Some(format!(
                    "Introspecting GraphQL schema from {}...",
                    tab.request.url
                ));
                let tab_id = tab.id.clone();
                let req = tab.request.clone();
                let ctx = self.state.active_template_context();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        let res = aura_engine::fetch_graphql_introspection(&req, &ctx).await;
                        let _ = this.update(&mut cx, |this, cx| {
                            this.state.is_graphql_introspecting = false;
                            match res {
                                Ok(schema) => {
                                    let count = schema.types.len();
                                    this.state.graphql_schemas.insert(tab_id.clone(), schema);
                                    this.state.show_graphql_schema = true;
                                    this.state.status_message =
                                        Some(format!("Loaded GraphQL schema ({count} types)"));
                                }
                                Err(e) => {
                                    this.state.status_message =
                                        Some(format!("GraphQL introspection failed: {e}"));
                                }
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            RequestEditorAction::ToggleGraphQLSchema => {
                self.state.show_graphql_schema = !self.state.show_graphql_schema;
            }
            RequestEditorAction::InsertGraphQLField(snippet) => {
                self.state.insert_graphql_field(&snippet);
            }
            RequestEditorAction::ToggleWsConnection => {
                if self.state.is_active_ws_connected() {
                    if let Some(tid) = self.state.active_tab().map(|t| t.id.clone()) {
                        self.state.disconnect_ws_tab(&tid);
                        self.state.status_message = Some("WebSocket disconnected".to_string());
                    }
                } else {
                    self.dispatch_connect_websocket(cx);
                }
            }
            RequestEditorAction::SendWsMessage => match self.state.send_active_ws_message() {
                Ok(()) => {
                    self.state.status_message = Some("Sent WebSocket message".to_string());
                }
                Err(e) => {
                    self.state.status_message = Some(e);
                }
            },
            RequestEditorAction::SaveWsTemplate => {
                self.state.save_active_ws_template();
                self.state.status_message = Some("Saved WebSocket message template".to_string());
            }
            RequestEditorAction::LoadWsTemplate(id) => {
                self.state.load_ws_template(&id);
            }
            RequestEditorAction::DeleteWsTemplate(id) => {
                self.state.delete_ws_template(&id);
            }
            RequestEditorAction::LoadProtoFile => {
                let Some(tab_id) = self.state.active_tab().map(|t| t.id.clone()) else {
                    return;
                };
                self.spawn_modal_file_dialog(
                    crate::services::WorkspaceService::proto_file_dialog(),
                    cx,
                    |d| async move { d.pick_file().await.map(|h| h.path().to_path_buf()) },
                    move |_this, path, cx| {
                        let Some(path) = path else {
                            return;
                        };
                        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                            let mut cx = cx.clone();
                            async move {
                                if let Ok(content) = tokio::fs::read_to_string(&path).await {
                                    let parsed = aura_core::grpc::parse_proto_file(&content);
                                    let _ = this.update(&mut cx, |this, cx| {
                                        match parsed {
                                            Ok(schema) => {
                                                let svc_count = schema.services.len();
                                                this.state.apply_proto_schema(
                                                    &tab_id,
                                                    Some(path.to_string_lossy().to_string()),
                                                    Some(content),
                                                    schema,
                                                );
                                                this.state.status_message = Some(format!(
                                                    "Loaded .proto schema ({svc_count} services)"
                                                ));
                                            }
                                            Err(e) => {
                                                this.state.status_message =
                                                    Some(format!("Failed to parse .proto: {e}"));
                                            }
                                        }
                                        cx.notify();
                                    });
                                }
                            }
                        })
                        .detach();
                    },
                );
            }
            RequestEditorAction::ReflectGrpcServices => {
                let Some(tab) = self.state.active_tab().cloned() else {
                    return;
                };
                let tab_id = tab.id.clone();
                let ctx = self.state.active_template_context();
                let url = ctx.render(&tab.request.url);
                let metadata: Vec<(String, String)> = tab
                    .request
                    .headers
                    .iter()
                    .filter(|h| h.enabled)
                    .map(|h| (ctx.render(&h.key), ctx.render(&h.value)))
                    .collect();
                let (resolved_settings, _) = self.state.resolve_active_request_settings();
                let verify_ssl = resolved_settings.verify_ssl;
                self.state.status_message = Some(format!("Reflecting gRPC services on {url}..."));
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        let res =
                            aura_engine::reflect_grpc_services(&url, &metadata, verify_ssl).await;
                        let _ = this.update(&mut cx, |this, cx| {
                            match res {
                                Ok(schema) => {
                                    let svc_count = schema.services.len();
                                    this.state.apply_proto_schema(&tab_id, None, None, schema);
                                    this.state.status_message = Some(format!(
                                        "Reflected {svc_count} gRPC service(s) from server"
                                    ));
                                }
                                Err(e) => {
                                    this.state.status_message =
                                        Some(format!("gRPC reflection failed: {e}"));
                                }
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            RequestEditorAction::SelectGrpcService(svc) => {
                self.state.select_grpc_service(svc);
            }
            RequestEditorAction::SelectGrpcMethod(m) => {
                self.state.select_grpc_method(m);
            }
            RequestEditorAction::GenerateGrpcSample => {
                self.state.generate_grpc_sample_payload();
            }
            RequestEditorAction::WrapSoapEnvelope(ver) => {
                self.state.wrap_active_xml_as_soap(ver);
                self.state.status_message = Some("Wrapped body in SOAP envelope".to_string());
            }
            RequestEditorAction::OpenWsdlImport => {
                self.state.open_wsdl_import_dialog();
            }
            _ => {}
        }
    }
}
