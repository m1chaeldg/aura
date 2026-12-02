use super::super::AuraWorkspaceView;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::{ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_env_editor_footer(&self, cx: &mut Context<Self>) -> DialogFooter {
        let Some(env_ed) = self.state.environment_editor.as_ref() else {
            return DialogFooter::new();
        };
        let Some(current_draft) = env_ed.current().cloned() else {
            return DialogFooter::new();
        };
        let is_existing = current_draft.original_path.is_some();
        let env_id = current_draft.profile.id.clone();
        let dirty_count = env_ed.dirty_count();
        let confirm_close = env_ed.confirm_close;
        let warning_color = cx.theme().warning;

        let eid_dup = env_id.clone();
        let eid_copy = env_id.clone();
        let eid_del = env_id.clone();
        DialogFooter::new()
            .when(!confirm_close, |f| {
                f.child(
                    Button::new("env-ed-dup-btn")
                        .label("Duplicate")
                        .small()
                        .secondary()
                        .rounded(ButtonRounded::Medium)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let _ = this.state.duplicate_environment_in_editor(&eid_dup);
                            cx.notify();
                        })),
                )
                .when(is_existing, |f| {
                    f.child(
                        Button::new("env-ed-copy-btn")
                            .label("Copy")
                            .small()
                            .secondary()
                            .rounded(ButtonRounded::Medium)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.copy_environment(&eid_copy);
                                cx.notify();
                            })),
                    )
                })
                .child(
                    Button::new("env-ed-del-btn")
                        .label("Delete")
                        .small()
                        .danger()
                        .rounded(ButtonRounded::Medium)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let has_path = this
                                .state
                                .environment_editor
                                .as_ref()
                                .and_then(|ed| ed.drafts.iter().find(|d| d.profile.id == eid_del))
                                .is_some_and(|d| d.original_path.is_some());
                            let target = if has_path {
                                this.state.prepare_delete_environment(&eid_del)
                            } else {
                                None
                            };
                            this.state.remove_environment_editor_draft(&eid_del);
                            if let Some((path, name)) = target {
                                let id_owned = eid_del.clone();
                                cx.spawn(
                                    move |this: gpui::WeakEntity<Self>, cx: &mut gpui::AsyncApp| {
                                        let mut cx = cx.clone();
                                        async move {
                                            if crate::services::WorkspaceService::delete_file(&path)
                                                .await
                                                .is_ok()
                                            {
                                                let _ = this.update(&mut cx, |this, cx| {
                                                    this.state.apply_deleted_environment(
                                                        &id_owned, &name,
                                                    );
                                                    cx.notify();
                                                });
                                            }
                                        }
                                    },
                                )
                                .detach();
                            }
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("env-ed-close-btn")
                        .label("Close")
                        .small()
                        .rounded(ButtonRounded::Medium)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.request_close_environment_editor();
                            cx.notify();
                        })),
                )
                .when(dirty_count > 1, |f| {
                    f.child(
                        Button::new("env-ed-save-all-btn")
                            .label(format!("Save All ({dirty_count})"))
                            .small()
                            .secondary()
                            .rounded(ButtonRounded::Medium)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Err(e) = this.state.save_all_environment_drafts() {
                                    this.state.status_message =
                                        Some(format!("Failed to save environments: {e}"));
                                }
                                cx.notify();
                            })),
                    )
                })
                .child(
                    Button::new("env-ed-save-btn")
                        .label(if current_draft.is_dirty {
                            "Save *"
                        } else {
                            "Save"
                        })
                        .primary()
                        .small()
                        .rounded(ButtonRounded::Medium)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Err(e) = this.state.save_environment_editor() {
                                this.state.status_message =
                                    Some(format!("Failed to save environment: {e}"));
                            }
                            cx.notify();
                        })),
                )
            })
            .when(confirm_close, |f| {
                f.child(
                    div()
                        .text_xs()
                        .text_color(warning_color)
                        .child(format!("Unsaved changes in {dirty_count} environment(s):")),
                )
                .child(
                    Button::new("env-ed-discard-close-btn")
                        .label("Discard")
                        .small()
                        .danger()
                        .rounded(ButtonRounded::Medium)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.close_environment_editor();
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("env-ed-cancel-close-btn")
                        .label("Cancel")
                        .small()
                        .rounded(ButtonRounded::Medium)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.cancel_close_environment_editor();
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("env-ed-save-close-btn")
                        .label("Save & Close")
                        .primary()
                        .small()
                        .rounded(ButtonRounded::Medium)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Err(e) = this.state.save_all_and_close_environment_editor() {
                                this.state.status_message =
                                    Some(format!("Failed to save environments: {e}"));
                            }
                            cx.notify();
                        })),
                )
            })
    }
}
