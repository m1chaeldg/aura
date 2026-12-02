mod content;
mod fields;

use super::AuraWorkspaceView;
use crate::app_state::EditorDialogState;
use crate::input_registry::InputRegistry;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::{ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_editor_dialog(
        dialog: &EditorDialogState,
        inputs: &InputRegistry,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (title, subtitle, width, body_el) = Self::dialog_content(dialog, inputs, cx);
        let view_for_close = cx.entity().clone();

        Dialog::new(cx)
            .w(px(width))
            .title(title)
            .on_close(move |_, _window, app| {
                view_for_close.update(app, |this, cx| {
                    this.state.cancel_editor_dialog();
                    cx.notify();
                });
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(subtitle),
                    )
                    .child(body_el),
            )
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("cancel-editor-dialog-btn")
                            .label("Cancel")
                            .small()
                            .rounded(ButtonRounded::Medium)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.cancel_editor_dialog();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("confirm-editor-dialog-btn")
                            .label("Save")
                            .primary()
                            .small()
                            .rounded(ButtonRounded::Medium)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.confirm_editor_dialog();
                                cx.notify();
                            })),
                    ),
            )
    }
}
