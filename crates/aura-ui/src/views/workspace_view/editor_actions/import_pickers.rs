use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(in crate::views::workspace_view) fn spawn_pick_wsdl_file(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.spawn_modal_file_dialog(
            crate::services::WorkspaceService::wsdl_file_dialog(),
            cx,
            |d| async move { d.pick_file().await.map(|h| h.path().to_path_buf()) },
            |_this, path, cx| {
                let Some(path) = path else {
                    return;
                };
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if let Ok(xml) = tokio::fs::read_to_string(&path).await {
                            let _ = this.update(&mut cx, |this, cx| {
                                if let Some(ref mut dlg) = this.state.wsdl_import_dialog {
                                    dlg.wsdl_text = xml;
                                    dlg.error = None;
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

    pub(in crate::views::workspace_view) fn spawn_pick_import_folder(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let workspace_root = self.state.workspace_store.workspace_root.clone();
        let existing_env_names: Vec<String> = self
            .state
            .environments
            .iter()
            .map(|(_, e)| e.name.clone())
            .collect();

        self.spawn_modal_file_dialog(
            crate::services::WorkspaceService::bruno_folder_dialog(),
            cx,
            |d| async move { d.pick_folder().await.map(|h| h.path().to_path_buf()) },
            move |this, folder_path, cx| {
                let Some(folder_path) = folder_path else {
                    return;
                };
                if let Some(ref mut dlg) = this.state.import_dialog {
                    dlg.is_importing = true;
                    dlg.error = None;
                }
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        let res: anyhow::Result<(
                            crate::app_state::ImportPreparedBundle,
                            Option<crate::app_state::ImportDiskSummary>,
                        )> = cx
                            .background_executor()
                            .spawn(async move {
                                let bruno =
                                    aura_sync::importers::import_bruno_directory(&folder_path)?;
                                let bundle = crate::app_state::ImportPreparedBundle {
                                    source_label: "Bruno".to_string(),
                                    collection: Some(bruno.collection),
                                    environments: bruno.environments,
                                    single_request: None,
                                };
                                let summary = if let Some(root) = workspace_root.as_deref() {
                                    Some(crate::app_state::persist_imported_bundle_to_disk(
                                        root,
                                        &existing_env_names,
                                        &bundle,
                                    )?)
                                } else {
                                    None
                                };
                                Ok((bundle, summary))
                            })
                            .await;

                        let _ = this.update(&mut cx, |this, cx| {
                            match res {
                                Ok((bundle, summary)) => {
                                    this.state.apply_imported_bundle_ui(bundle, summary);
                                }
                                Err(e) => {
                                    if let Some(ref mut dlg) = this.state.import_dialog {
                                        dlg.is_importing = false;
                                        dlg.error = Some(format!("{e}"));
                                    }
                                }
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            },
        );
    }

    pub(in crate::views::workspace_view) fn spawn_pick_import_file(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.spawn_modal_file_dialog(
            crate::services::WorkspaceService::import_file_dialog(),
            cx,
            |d| async move { d.pick_file().await.map(|h| h.path().to_path_buf()) },
            |_this, path, cx| {
                let Some(path) = path else {
                    return;
                };
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if let Ok(content) = tokio::fs::read_to_string(&path).await {
                            let _ = this.update(&mut cx, |this, cx| {
                                if let Some(ref mut dlg) = this.state.import_dialog {
                                    dlg.text_input = content;
                                    dlg.error = None;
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

    pub(in crate::views::workspace_view) fn spawn_import_from_text(
        &mut self,
        text: String,
        format: crate::app_state::ImportFormatTab,
        cx: &mut Context<Self>,
    ) {
        let workspace_root = self.state.workspace_store.workspace_root.clone();
        let existing_env_names: Vec<String> = self
            .state
            .environments
            .iter()
            .map(|(_, e)| e.name.clone())
            .collect();

        if let Some(ref mut dlg) = self.state.import_dialog {
            dlg.is_importing = true;
            dlg.error = None;
        }
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res: anyhow::Result<(
                    crate::app_state::ImportPreparedBundle,
                    Option<crate::app_state::ImportDiskSummary>,
                )> = cx
                    .background_executor()
                    .spawn(async move {
                        let bundle =
                            crate::app_state::AuraAppState::parse_import_text(&text, format)?;
                        let summary = if bundle.single_request.is_none() {
                            if let Some(root) = workspace_root.as_deref() {
                                Some(crate::app_state::persist_imported_bundle_to_disk(
                                    root,
                                    &existing_env_names,
                                    &bundle,
                                )?)
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        Ok((bundle, summary))
                    })
                    .await;

                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok((bundle, summary)) => {
                            this.state.apply_imported_bundle_ui(bundle, summary);
                        }
                        Err(e) => {
                            if let Some(ref mut dlg) = this.state.import_dialog {
                                dlg.is_importing = false;
                                dlg.error = Some(format!("{e}"));
                            }
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
