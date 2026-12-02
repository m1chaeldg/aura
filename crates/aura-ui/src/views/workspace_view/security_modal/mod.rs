mod keychain_and_certs;
mod vault_profiles;

use super::AuraWorkspaceView;
use crate::theme::subtle_surface;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_security_vault_modal(&self, el: Div, cx: &mut Context<Self>) -> Div {
        if !self.state.is_security_vault_modal_open {
            return el;
        }

        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let radius = cx.theme().radius;
        let surface = subtle_surface(cx);
        let _certs = self.state.domain_client_certs.clone();
        let cache_count = aura_engine::secret_cache_len();

        el.child(
            Dialog::new(cx)
                .w(px(740.0))
                .title("Security: OS Keychain, Secret Vaults, KeePass & Domain mTLS")
                .on_close({
                    let view = cx.entity().clone();
                    move |_, _, app| {
                        view.update(app, |this, cx| {
                            this.state.is_security_vault_modal_open = false;
                            cx.notify();
                        });
                    }
                })
                .child(
                    v_flex()
                        .id("security-vault-modal-scroll")
                        .gap_3()
                        .max_h(px(560.0))
                        .overflow_y_scroll()
                        // 0. Secret Cache Bar
                        .child(
                            h_flex()
                                .justify_between()
                                .px_3()
                                .py_2()
                                .rounded(radius)
                                .bg(surface)
                                .border_1()
                                .border_color(border)
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(format!(
                                            "In-memory secret cache: {cache_count} cached entry(s) (TTL: {}s)",
                                            self.state.vault_config.cache_ttl_secs
                                        )),
                                )
                                .child(
                                    Button::new("vault-clear-cache-btn")
                                        .label("Clear Secret Cache")
                                        .xsmall()
                                        .outline()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            aura_engine::clear_secret_cache();
                                            this.state.status_message = Some("Cleared in-memory secret cache".to_string());
                                            cx.notify();
                                        })),
                                ),
                        )
                        // 1. OS Keychain Manager
                        // 1. OS Keychain Manager
                        .child(self.render_keychain_section(border, muted, fg, radius, surface, cx))
                        // 2. HashiCorp Vault & AWS Secrets Manager Profiles
                        .child(self.render_vault_profiles_section(border, muted, fg, radius, surface, cx))
                        // 3. Per-Domain mTLS Client Certificates
                        .child(self.render_mtls_certs_section(border, muted, fg, radius, surface, cx)),
                )
                .footer(
                    DialogFooter::new()
                        .child(
                            Button::new("vault-save-close-btn")
                                .label("Save & Close")
                                .primary()
                                .small()
                                .rounded(ButtonRounded::Medium)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.persist_security_preferences();
                                    this.state.is_security_vault_modal_open = false;
                                    this.state.status_message =
                                        Some("Saved vault and certificate settings".to_string());
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }
}
