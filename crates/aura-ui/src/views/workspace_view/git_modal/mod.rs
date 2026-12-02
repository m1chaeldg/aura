//! Modular Built-in Git UI modal: status, diff viewer, stage/commit, branches, and push/pull.

mod branches_and_commits;
mod changes_and_diff;

use super::AuraWorkspaceView;
use crate::theme::{icon, subtle_surface};
use aura_sync::GitStatusSnapshot;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_git_modal(&self, el: Div, cx: &mut Context<Self>) -> Div {
        if !self.state.git.is_open {
            return el;
        }

        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let radius = cx.theme().radius;
        let surface = subtle_surface(cx);
        let busy = self.state.git.is_busy;
        let snap_opt = self.state.git.snapshot.clone();
        let dir_display = self.state.git_workspace_dir().display().to_string();

        let content = match snap_opt {
            Some(ref snap) if snap.is_repo => {
                self.render_git_repo_body(snap, border, muted, fg, radius, surface, busy, cx)
            }
            _ => self.render_git_uninitialized_body(
                &dir_display,
                border,
                muted,
                fg,
                radius,
                surface,
                busy,
                cx,
            ),
        };

        el.child(
            Dialog::new(cx)
                .w(px(900.0))
                .title("Git Version Control")
                .on_close({
                    let view = cx.entity().clone();
                    move |_, _, app| {
                        view.update(app, |this, cx| {
                            this.state.git.is_open = false;
                            cx.notify();
                        });
                    }
                })
                .child(content)
                .footer(
                    DialogFooter::new()
                        .child(
                            Button::new("git-refresh-footer-btn")
                                .icon(icon(IconName::RefreshCw))
                                .label(if busy { "Working..." } else { "Refresh Status" })
                                .small()
                                .outline()
                                .rounded(ButtonRounded::Medium)
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.spawn_git_refresh(cx);
                                })),
                        )
                        .child(
                            Button::new("git-close-btn")
                                .label("Close")
                                .primary()
                                .small()
                                .rounded(ButtonRounded::Medium)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.git.is_open = false;
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_git_uninitialized_body(
        &self,
        dir_display: &str,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        v_flex()
            .gap_3()
            .p_4()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child("This workspace is not yet a Git repository"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(format!("Workspace path: {dir_display}")),
            )
            .when_some(self.state.git.error.clone(), |d, err| {
                d.child(div().text_xs().text_color(cx.theme().red).child(err))
            })
            .child(
                h_flex().gap_2().child(
                    Button::new("git-init-repo-btn")
                        .icon(icon(IconName::Plus))
                        .label("Initialize Git Repository")
                        .primary()
                        .small()
                        .rounded(ButtonRounded::Medium)
                        .disabled(busy)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.spawn_git_init(cx);
                        })),
                ),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_git_repo_body(
        &self,
        snap: &GitStatusSnapshot,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let sync_label = match (snap.ahead, snap.behind) {
            (0, 0) => None,
            (a, b) => Some(format!("ahead {a} / behind {b}")),
        };

        v_flex()
            .gap_2p5()
            .max_h(px(580.0))
            // Header toolbar: branch badge + remote Pull/Push
            .child(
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
                            .gap_2()
                            .items_center()
                            .child(
                                Tag::info()
                                    .small()
                                    .child(format!("Branch: {}", snap.branch)),
                            )
                            .when_some(sync_label, |el, s| {
                                el.child(Tag::secondary().xsmall().child(s))
                            })
                            .when(!snap.has_remote, |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("(No remote configured)"),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .child(
                                Button::new("git-pull-btn")
                                    .label("Pull")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .disabled(busy || !snap.has_remote)
                                    .tooltip("Pull changes from remote (git pull)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_git_pull(cx);
                                    })),
                            )
                            .child(
                                Button::new("git-push-btn")
                                    .label("Push")
                                    .xsmall()
                                    .primary()
                                    .rounded(ButtonRounded::Small)
                                    .disabled(busy || !snap.has_remote)
                                    .tooltip("Push commits to remote (git push)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_git_push(cx);
                                    })),
                            ),
                    ),
            )
            // Branch switcher & new branch creation
            .child(self.render_git_branches_bar(snap, border, muted, radius, surface, busy, cx))
            // Split View: Changes + Commit on Left | Diff Viewer on Right
            .child(
                h_flex()
                    .gap_2p5()
                    .h(px(330.0))
                    .items_stretch()
                    .child(self.render_git_changes_pane(
                        snap, border, muted, fg, radius, surface, busy, cx,
                    ))
                    .child(self.render_git_diff_pane(border, muted, fg, radius, surface, cx)),
            )
            // Recent commits strip
            .when(!snap.recent_commits.is_empty(), |el| {
                el.child(self.render_git_recent_commits(snap, border, muted, fg, radius, surface))
            })
            // Status / error banners
            .when_some(self.state.git.last_output.clone(), |el, out| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().green)
                        .truncate()
                        .child(out),
                )
            })
            .when_some(self.state.git.error.clone(), |el, err| {
                el.child(div().text_xs().text_color(cx.theme().red).child(err))
            })
    }
}
