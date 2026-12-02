use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::theme::icon;
use aura_sync::GitStatusSnapshot;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl AuraWorkspaceView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_git_branches_bar(
        &self,
        snap: &GitStatusSnapshot,
        border: Hsla,
        muted: Hsla,
        radius: Pixels,
        surface: Hsla,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        h_flex()
            .justify_between()
            .gap_2()
            .p_2()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .flex_1()
                    .items_center()
                    .child(div().text_xs().text_color(muted).child("Branches:"))
                    .children(snap.branches.iter().enumerate().map(|(idx, b)| {
                        let name = b.name.clone();
                        let click_name = name.clone();
                        let btn = Button::new(ElementId::NamedInteger(
                            "git-branch-chip".into(),
                            idx as u64,
                        ))
                        .label(name)
                        .xsmall()
                        .rounded(ButtonRounded::Small)
                        .disabled(busy || b.is_current)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.spawn_git_checkout_branch(click_name.clone(), cx);
                        }));
                        if b.is_current {
                            btn.primary()
                        } else {
                            btn.outline()
                        }
                    })),
            )
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(div().w(px(170.0)).when_some(
                        self.inputs.get_input(&InputKey::GitNewBranchName),
                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                    ))
                    .child(
                        Button::new("git-create-branch-btn")
                            .icon(icon(IconName::Plus))
                            .label("New Branch")
                            .xsmall()
                            .secondary()
                            .rounded(ButtonRounded::Small)
                            .disabled(busy || self.state.git.new_branch_name.trim().is_empty())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.spawn_git_create_branch(cx);
                            })),
                    ),
            )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_git_recent_commits(
        &self,
        snap: &GitStatusSnapshot,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
    ) -> Div {
        v_flex()
            .gap_1()
            .p_2()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child("RECENT COMMITS"),
            )
            .children(snap.recent_commits.iter().take(4).map(|c| {
                h_flex()
                    .justify_between()
                    .gap_2()
                    .text_xs()
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_1()
                            .overflow_hidden()
                            .child(Tag::secondary().xsmall().child(c.short_hash.clone()))
                            .child(div().text_color(fg).truncate().child(c.message.clone())),
                    )
                    .child(
                        div()
                            .text_color(muted)
                            .child(format!("{} â€¢ {}", c.author, c.relative_time)),
                    )
            }))
    }
}
