//! Settings' Account card in the glass look, as the mockup's: who plays now (a big head, the
//! name, how), and the Microsoft card beside it with its white Sign in with Microsoft button.
//!
//! Not in the mockup, kept in its patterns: the Microsoft accounts already signed in (in the
//! Microsoft card, with Play as, Refresh and Sign out), the sign-in's code, progress and problems.

use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use horizon_theme::glass::{ink, radius};

impl Launcher {
    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        let wide = self.window_width >= crate::glass_home::WIDE;
        // Signed out, "who plays" would only repeat the Microsoft card's call to sign in.
        let offline = self.glass_offline_accounts_card(cx);
        if self.accounts.selected().is_none() {
            return div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(self.glass_microsoft_card(cx).w_full())
                .child(offline.w_full());
        }
        let left = self.glass_who_plays();
        let right = self.glass_microsoft_card(cx);
        if wide {
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(8.))
                        .child(left.flex_1().min_w(px(280.)).p(px(20.)))
                        .child(right.flex_none().w(px(360.))),
                )
                .child(offline.w_full())
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(left.w_full().min_w_0().p(px(20.)))
                .child(right.w_full())
                .child(offline.w_full())
        }
    }

    /// The player now.
    fn glass_who_plays(&self) -> Div {
        let t = self.theme;
        let (uuid, name, status) = match self.accounts.selected() {
            Some(a) => (
                Some(a.uuid.clone()),
                a.name.clone(),
                (Tone::Live, tr("Microsoft account · online servers too")),
            ),
            None => (
                None,
                tr("Sign in with Microsoft").to_string(),
                (Tone::Off, tr(account::NEEDS_OWNER)),
            ),
        };
        let head = div()
            .flex_none()
            .size(px(56.))
            .rounded(px(14.))
            .overflow_hidden()
            .child(
                self.profile_heads
                    .draw(uuid.as_deref(), 56., self.scale, &t),
            );
        let header = div().flex().items_center().gap(px(16.)).child(head).child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(10.))
                .child(
                    div()
                        .font_family(horizon_theme::glass::DISPLAY_FONT)
                        .font_weight(FontWeight::SEMIBOLD)
                        // A compact summary: the top bar and the account rows name the
                        // player too, so this is no page headline.
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .text_color(white(ink::FULL))
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(ui::dot(status.0).mt(px(7.)))
                        .child(
                            ui::text(14., FontWeight::NORMAL, 0.65)
                                .flex_1()
                                .min_w_0()
                                .line_height(px(21.))
                                .child(status.1),
                        ),
                ),
        );

        div().flex().flex_col().child(header)
    }

    /// The Microsoft card: the accounts signed in here, then adding one (the mockup's card).
    fn glass_microsoft_card(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let has_accounts = !self.accounts.accounts.is_empty();
        let (rows, _) = if has_accounts {
            ui::flat_rows(|| self.microsoft_rows(cx))
        } else {
            (div(), 0)
        };
        let (title, detail, action) = self.sign_in_parts(cx);
        let configured = account::client_id().is_some();
        let idle = self.sign_in_state.is_none()
            || matches!(self.sign_in_state, Some(SignInState::Done(_)));
        let first = !has_accounts && self.sign_in_target.is_none();
        let heading = if first {
            tr("Play online with your Microsoft account").to_string()
        } else {
            title
        };
        let note: AnyElement = if first && configured && self.sign_in_state.is_none() {
            div()
                .child(tr(
                    "Sign in with the account that owns Minecraft: Java Edition. Your name and \
                     skin come along to online servers, like in other launchers.",
                ))
                .into_any_element()
        } else {
            detail.into_any_element()
        };
        // Adding an account is the mockup's white button; signing one in again, the code and
        // the waiting keep their own buttons.
        let button: Option<AnyElement> = if configured && idle && self.sign_in_target.is_none() {
            Some(
                keyboard(
                    div()
                        .id("glass-sign-in")
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .h(px(48.))
                        .w_full()
                        .mt(px(24.))
                        .rounded(px(radius::ROW))
                        .bg(gpui::white())
                        // On a light plate, Microsoft's white button keeps an edge.
                        .when(ui::light(), |d| d.border_1().border_color(ui::white(0.15)))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .font_family(horizon_theme::glass::FONT)
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(0x100a1f))
                        .child(microsoft::logo(18.))
                        .child(tr("Sign in with Microsoft")),
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.start_sign_in();
                    cx.notify();
                }))
                .into_any_element(),
            )
        } else {
            action.map(|a| div().mt(px(20.)).child(a).into_any_element())
        };
        div()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .bg(white(0.045))
            .border_1()
            .border_color(white(ui::edge::REST))
            .p(px(24.))
            .when(has_accounts, |d| {
                d.child(rows.mx(px(-16.)).mt(px(-16.)).mb(px(16.)))
            })
            .child(microsoft::logo(36.))
            .child(
                div()
                    .mt(px(20.))
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(22.))
                    .line_height(px(27.5))
                    .text_color(white(ink::FULL))
                    .child(heading),
            )
            .child(
                ui::text(14., FontWeight::NORMAL, 0.65)
                    .mt(px(8.))
                    .line_height(px(21.7))
                    .child(note),
            )
            .children(button)
            .when(configured, |d| {
                d.child(
                    ui::text(12., FontWeight::NORMAL, 0.45)
                        .mt(px(12.))
                        .line_height(px(18.))
                        .child(tr(
                            "Microsoft's own page opens in your browser. Horizon never sees your \
                             password.",
                        )),
                )
            })
    }

    /// Offline (cracked) accounts card: list, select, remove, and add one by name.
    pub(crate) fn glass_offline_accounts_card(&mut self, cx: &mut Context<Self>) -> Div {
        use crate::glass_ui::{self as ui, white};
        use horizon_theme::glass::{ink, radius};
        let t = self.theme;
        let oa = horizon_launcher::offline_accounts::OfflineAccounts::load();
        let has = !oa.accounts.is_empty();
        let rows: Vec<AnyElement> = oa
            .accounts
            .iter()
            .map(|a| {
                let selected = oa.selected.as_ref() == Some(&a.name);
                let remove_name = a.name.clone();
                let select_name = a.name.clone();
                let select_id = format!("offline-select-{}", a.name);
                let remove_id = format!("offline-remove-{}", a.name);
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(40.))
                    .px(px(16.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                div()
                                    .size(px(8.))
                                    .rounded_full()
                                    .bg(if selected {
                                        ui::color(horizon_theme::glass::ACCENT)
                                    } else {
                                        white(0.2)
                                    }),
                            )
                            .child(
                                ui::text(14., FontWeight::NORMAL, if selected { ink::FULL } else { ink::BODY })
                                    .child(a.name.clone()),
                            )
                            .child(
                                ui::text(12., FontWeight::NORMAL, ink::QUIET).child(format!("({})", a.model)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .child(
                                ui::quiet(select_id, if selected { tr("Selected") } else { tr("Play as") }, 28., &t)
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        let mut o = horizon_launcher::offline_accounts::OfflineAccounts::load();
                                        if let Err(e) = o.select(&select_name) {
                                            this.offline_account_error = Some(e);
                                        } else if let Err(e) = o.save() {
                                            this.offline_account_error = Some(e);
                                        } else {
                                            this.offline_account_error = None;
                                        }
                                        cx.notify();
                                        let _ = this;
                                    })),
                            )
                            .child(
                                ui::quiet(remove_id, tr("Remove"), 28., &t).on_click(cx.listener(
                                    move |this, _: &ClickEvent, _, cx| {
                                        let mut o = horizon_launcher::offline_accounts::OfflineAccounts::load();
                                        if let Err(e) = o.remove(&remove_name) {
                                            this.offline_account_error = Some(e);
                                        } else if let Err(e) = o.save() {
                                            this.offline_account_error = Some(e);
                                        } else {
                                            this.offline_account_error = None;
                                        }
                                        cx.notify();
                                        let _ = this;
                                    },
                                )),
                            ),
                    )
                    .into_any_element()
            })
            .collect();
        let rows_el = if has {
            div().flex().flex_col().children(rows).into_any_element()
        } else {
            div()
                .child(ui::text(13., FontWeight::NORMAL, ink::QUIET).child(tr("No offline account yet.")))
                .into_any_element()
        };

        let focused = self.offline_account_input_focused;
        let input_el = div()
            .id("offline-account-input")
            .track_focus(&self.offline_account_input_focus)
            .child(crate::pad_nav::field(&self.offline_account_input_focus))
            .h(px(36.))
            .px(px(10.))
            .rounded(px(radius::ROW))
            .bg(white(if focused { 0.11 } else { 0.06 }))
            .border_1()
            .border_color(if focused {
                ui::color(horizon_theme::glass::ACCENT).opacity(0.7)
            } else {
                white(ui::edge::REST)
            })
            .flex()
            .items_center()
            .cursor_text()
            .child(line_edit::content(
                &self.offline_account_input,
                &t,
                focused,
                false,
                false,
                tr("Player name"),
            ))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.offline_account_input_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.offline_account_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => {
                        if this.offline_account_input.text().is_empty() {
                            window.blur(cx);
                        } else {
                            this.offline_account_input.set(String::new());
                        }
                    }
                    line_edit::Key::Enter => {
                        let name = this.offline_account_input.text().to_string();
                        let mut o = horizon_launcher::offline_accounts::OfflineAccounts::load();
                        match o.add(name.clone(), "classic".into()) {
                            Ok(()) => match o.save() {
                                Ok(()) => {
                                    this.offline_account_input.set(String::new());
                                    this.offline_account_error = None;
                                }
                                Err(e) => this.offline_account_error = Some(e),
                            },
                            Err(e) => this.offline_account_error = Some(e),
                        }
                        cx.notify();
                    }
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let input_el = line_edit::mouse(input_el, cx, |this| &mut this.offline_account_input);

        let add_btn = ui::button(
            "offline-add".into(),
            tr("Add").into(),
            Kind::Secondary,
            &t,
        )
        .h(px(36.))
        .px(px(16.))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            let name = this.offline_account_input.text().to_string();
            if name.is_empty() {
                return;
            }
            let mut o = horizon_launcher::offline_accounts::OfflineAccounts::load();
            match o.add(name, "classic".into()) {
                Ok(()) => match o.save() {
                    Ok(()) => {
                        this.offline_account_input.set(String::new());
                        this.offline_account_error = None;
                    }
                    Err(e) => this.offline_account_error = Some(e),
                },
                Err(e) => this.offline_account_error = Some(e),
            }
            cx.notify();
        }));

        div()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .bg(white(0.045))
            .border_1()
            .border_color(white(ui::edge::REST))
            .p(px(24.))
            .child(
                div()
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(18.))
                    .text_color(white(ink::FULL))
                    .child(tr("Offline (cracked) accounts")),
            )
            .child(
                ui::text(13., FontWeight::NORMAL, ink::QUIET)
                    .mt(px(4.))
                    .child(tr("Play without a Microsoft account. Name must follow Minecraft's rules.")),
            )
            .child(div().mt(px(12.)).child(rows_el))
            .child(
                div()
                    .mt(px(12.))
                    .flex()
                    .gap(px(8.))
                    .child(input_el.flex_1())
                    .child(add_btn),
            )
            .when(self.offline_account_error.is_some(), |d| {
                d.child(
                    ui::text(12., FontWeight::NORMAL, ink::QUIET)
                        .mt(px(8.))
                        .text_color(gpui::rgb(0xff6b6b))
                        .child(self.offline_account_error.clone().unwrap_or_default()),
                )
            })
    }
}
