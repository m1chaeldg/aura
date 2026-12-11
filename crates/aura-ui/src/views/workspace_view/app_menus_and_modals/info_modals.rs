use super::super::AuraWorkspaceView;
use crate::keybindings::{Action, KeybindingPreset};
use crate::services::{UpdateService, CURRENT_VERSION, GITHUB_REPO};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_info_modals(&self, el: Div, cx: &mut Context<Self>) -> Div {
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let border = cx.theme().border;
        let radius = cx.theme().radius;

        el
        .when(self.state.is_update_modal_open, |el| {
            let view_close = cx.entity().clone();
            let release = self.state.update_available.clone();
            let status_msg = self
                .state
                .update_status_message
                .clone()
                .unwrap_or_else(|| format!("Current version: v{CURRENT_VERSION}"));

            el.child(
                Dialog::new(cx)
                    .w(px(500.0))
                    .title("Aura Software Update")
                    .on_close(move |_, _window, app| {
                        view_close.update(app, |this, cx| {
                            this.state.is_update_modal_open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        v_flex()
                            .gap_3()
                            .child(div().text_xs().text_color(fg).child(status_msg))
                            .child(
                                Checkbox::new("update-modal-include-prereleases")
                                    .checked(self.state.include_prereleases)
                                    .label("Include pre-release builds (alpha, beta, rc)")
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.state.include_prereleases = *checked;
                                        this.save_preferences_sync();
                                        cx.notify();
                                    })),
                            )
                            .when_some(release.clone(), |el, info| {
                                let is_pre = info.prerelease;
                                el.child(
                                    v_flex()
                                        .gap_2()
                                        .p_3()
                                        .rounded(radius)
                                        .border_1()
                                        .border_color(border)
                                        .child(
                                            h_flex()
                                                .justify_between()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(fg)
                                                        .child(info.name.clone()),
                                                )
                                                .child(
                                                    h_flex()
                                                        .gap_1p5()
                                                        .items_center()
                                                        .when(is_pre, |d| {
                                                            d.child(
                                                                Tag::warning()
                                                                    .xsmall()
                                                                    .child("Pre-release"),
                                                            )
                                                        })
                                                        .child(
                                                            Tag::success()
                                                                .xsmall()
                                                                .child(info.tag_name),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .id("update-release-notes-scroll")
                                                .max_h(px(200.))
                                                .overflow_y_scrollbar()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(if info.body.trim().is_empty() {
                                                    "No release notes provided.".to_string()
                                                } else {
                                                    info.body.clone()
                                                }),
                                        ),
                                )
                            }),
                    )
                    .footer({
                        let mut footer = DialogFooter::new();
                        if let Some(info) = release {
                            let html_url = info.html_url.clone();
                            footer = footer.child(
                                Button::new("update-open-browser-btn")
                                    .label("Open Release Page")
                                    .small()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(move |this, _, _window, cx| {
                                        if let Err(e) = UpdateService::open_url_in_browser(&html_url)
                                        {
                                            this.state.update_status_message =
                                                Some(format!("Failed to open browser: {e}"));
                                            cx.notify();
                                        }
                                    })),
                            );
                            if let (Some(url), Some(asset)) =
                                (info.asset_download_url, info.asset_name)
                            {
                                footer = footer.child(
                                    Button::new("update-install-btn")
                                        .label(if self.state.update_installing {
                                            "Installing..."
                                        } else {
                                            "Download & Install Update"
                                        })
                                        .small()
                                        .primary()
                                        .rounded(ButtonRounded::Medium)
                                        .on_click(cx.listener(move |this, _, _window, cx| {
                                            this.spawn_install_update(
                                                url.clone(),
                                                asset.clone(),
                                                cx,
                                            );
                                        })),
                                );
                            }
                        } else {
                            footer = footer.child(
                                Button::new("update-recheck-btn")
                                    .label("Check Again")
                                    .small()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.spawn_check_for_updates(true, cx);
                                    })),
                            );
                        }
                        footer.child(
                            Button::new("update-close-btn")
                                .label("Close")
                                .small()
                                .ghost()
                                .rounded(ButtonRounded::Medium)
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.is_update_modal_open = false;
                                    cx.notify();
                                })),
                        )
                    }),
            )
        })
        .when(self.state.is_about_modal_open, |el| {
            let view_close = cx.entity().clone();
            el.child(
                Dialog::new(cx)
                    .w(px(420.0))
                    .title("About Aura")
                    .on_close(move |_, _window, app| {
                        view_close.update(app, |this, cx| {
                            this.state.is_about_modal_open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(Tag::primary().small().child("Aura"))
                                    .child(
                                        Tag::secondary()
                                            .small()
                                            .child(format!("v{CURRENT_VERSION}")),
                                    ),
                            )
                            .child(div().text_xs().text_color(fg).child(
                                "High-performance desktop REST, GraphQL, gRPC, WebSocket & SOAP API client.",
                            ))
                            .child(div().text_xs().text_color(muted).child(
                                "Built with Rust, GPUI, Tokio, and sandboxed deno_core V8 scripting.",
                            ))
                            .child(div().text_xs().text_color(muted).child(format!(
                                "Repository: https://github.com/{GITHUB_REPO}"
                            ))),
                    )
                    .footer(
                        DialogFooter::new()
                            .child(
                                Button::new("about-open-repo-btn")
                                    .label("Open GitHub Repo")
                                    .small()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|_this, _, _window, _cx| {
                                        let url = format!("https://github.com/{GITHUB_REPO}");
                                        let _ = UpdateService::open_url_in_browser(&url);
                                    })),
                            )
                            .child(
                                Button::new("about-check-updates-btn")
                                    .label("Check for Updates")
                                    .small()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.state.is_about_modal_open = false;
                                        this.spawn_check_for_updates(true, cx);
                                    })),
                            )
                            .child(
                                Button::new("about-close-btn")
                                    .label("Close")
                                    .small()
                                    .primary()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.state.is_about_modal_open = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
        })
        .when(self.state.is_help_modal_open, |el| {
            let view_close = cx.entity().clone();
            let repo_url = format!("https://github.com/{GITHUB_REPO}");
            let docs_url = format!("https://github.com/{GITHUB_REPO}/tree/main/docs");
            let preset = self.state.keybinding_preset;
            let palette_hint = if preset == KeybindingPreset::VsCode {
                "Ctrl+K / Ctrl+P".to_string()
            } else {
                preset.primary_shortcut(Action::OpenCommandPalette).to_string()
            };
            let shortcuts_summary = format!(
                "{}: Command Palette · {}: New Request · {}: Save · {}: Close Tab · {}: Send Request · {}/{}: Switch Tabs · {}: Toggle Layout · {}: Reset Split 50/50 · {}: Logs · Sidebar: Arrows, Enter, F2 (Rename), Del, Ctrl+D/C/V",
                palette_hint,
                preset.primary_shortcut(Action::NewRequest),
                preset.primary_shortcut(Action::SaveRequest),
                preset.primary_shortcut(Action::CloseActiveTab),
                preset.primary_shortcut(Action::SendRequest),
                preset.primary_shortcut(Action::NextTab),
                preset.primary_shortcut(Action::PrevTab),
                preset.primary_shortcut(Action::ToggleLayout),
                preset.primary_shortcut(Action::ResetDivider),
                preset.primary_shortcut(Action::ToggleLogViewer),
            );
            let help_sections: Vec<(&str, String)> = vec![
                (
                    "Full Documentation & Sample Collections",
                    "Complete guides for using Aura, writing pre-request & post-response scripts, creating declarative [assert] & BDD tests, request chaining, and load testing — plus ready-to-run .aura examples — live in the GitHub repository (docs/ & docs/examples/).".to_string(),
                ),
                (
                    "Keyboard Shortcuts",
                    shortcuts_summary,
                ),
                (
                    "Variables, Environments & Secrets",
                    "Precedence: Request → Active Environment → Collection → Built-in ({{$uuid}}, {{$timestamp}}, {{$randomEmail}}) → OS Env ({{$VAR}}). Secrets: keyring://, vault://, aws-sm://, keepass://.".to_string(),
                ),
                (
                    "Pre-Request, Post-Response & BDD Tests",
                    "Use aura.variables.get/set, fetch(), aura.sendRequest(), aura.setNextRequest(), describe/it/test/expect, and offline faker.* in the Scripts and Tests tabs.".to_string(),
                ),
                (
                    "Declarative [assert] & [extractors]",
                    "Zero-JS rules in .aura Spec or Tests tab: e.g. res.status = \"== 200\", res.body.id = \"isNumber\", or [extractors] token = \"jsonpath:$.token\".".to_string(),
                ),
                (
                    "Local & Production Mock Server (When/Then & .toml)",
                    "Open Mock Server from the toolbar or Ctrl+K. Build Outlook-style WHEN (ALL/ANY/NOT) conditions and THEN responses, edit Visual or Code (.toml) with live two-way sync saved per collection (<collection>/mocks/<profile>.toml), or run headlessly via `aura mock -c default.toml --watch` (with /_mock/health, /_mock/logs, and CORS preflight).".to_string(),
                ),
            ];
            el.child(
                Dialog::new(cx)
                    .w(px(560.0))
                    .title("Aura Help & Documentation")
                    .on_close(move |_, _window, app| {
                        view_close.update(app, |this, cx| {
                            this.state.is_help_modal_open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        v_flex()
                            .id("help-modal-scroll")
                            .max_h(px(380.))
                            .overflow_y_scrollbar()
                            .gap_2()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .p_2p5()
                                    .rounded(radius)
                                    .border_1()
                                    .border_color(cx.theme().primary)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(fg)
                                            .child("GitHub Repository & Online Documentation"),
                                    )
                                    .child(div().text_xs().text_color(muted).child(format!(
                                        "Repository: {repo_url}"
                                    )))
                                    .child(div().text_xs().text_color(muted).child(format!(
                                        "Docs & Examples: {docs_url}"
                                    ))),
                            )
                            .children(help_sections.into_iter().map(|(title, body)| {
                                v_flex()
                                    .gap_1()
                                    .p_2p5()
                                    .rounded(radius)
                                    .border_1()
                                    .border_color(border)
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(fg)
                                            .child(title),
                                    )
                                    .child(div().text_xs().text_color(muted).child(body))
                            })),
                    )
                    .footer(
                        DialogFooter::new()
                            .child(
                                Button::new("help-open-docs-btn")
                                    .label("Open Docs on GitHub")
                                    .small()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(move |_this, _, _window, _cx| {
                                        let _ = UpdateService::open_url_in_browser(&docs_url);
                                    })),
                            )
                            .child(
                                Button::new("help-open-repo-btn")
                                    .label("Open GitHub Repo")
                                    .small()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(move |_this, _, _window, _cx| {
                                        let _ = UpdateService::open_url_in_browser(&repo_url);
                                    })),
                            )
                            .child(
                                Button::new("help-close-btn")
                                    .label("Close")
                                    .small()
                                    .primary()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.state.is_help_modal_open = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
        })
    }
}
