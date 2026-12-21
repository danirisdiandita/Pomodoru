use gpui::{div, prelude::*, px, Context, FontWeight};
use pomodoru::model::TimerSettings;

use crate::theme::*;
use crate::ui::main_view::MainView;
use crate::ui::widgets::*;

type Field = (&'static str, &'static str, fn(&mut TimerSettings) -> &mut u32, u32, u32, &'static str);

const FIELDS: [Field; 4] = [
    ("focus", "Focus", |s| &mut s.focus_minutes, 1, 180, "min"),
    ("short", "Short break", |s| &mut s.short_break_minutes, 1, 60, "min"),
    ("long", "Long break", |s| &mut s.long_break_minutes, 1, 120, "min"),
    ("every", "Long break after", |s| &mut s.long_break_every, 1, 12, "focus"),
];

impl MainView {
    pub fn render_settings(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let settings = app.settings();
        let signed_in = app.signed_in();
        let signing_in = app.signing_in;
        let email = app.cache.user.as_ref().filter(|_| signed_in).map(|u| u.email.clone());
        let api_url = app.api_url.clone();
        let data_dir = app.store.dir().display().to_string();
        let unsynced = app.outbox.len();
        let rejected = app.rejected.len();
        let backend = match app.backend {
            crate::platform::Backend::Mac => "macOS: mini timer stays on top",
            crate::platform::Backend::X11 => "X11 (XWayland): mini timer stays on top",
            crate::platform::Backend::Wayland => "Wayland: mini timer uses layer-shell when available",
        };

        let timer_card = card()
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(div().text_size(TEXT_HEADING).child("Timer"))
            .children(FIELDS.iter().map(|&(id, name, field, min, max, unit)| {
                let mut copy = settings;
                let value = *field(&mut copy);
                let change = move |delta: i32| {
                    move |this: &mut MainView, _: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut Context<MainView>| {
                        let mut next = this.app.read(cx).settings();
                        let slot = field(&mut next);
                        *slot = (*slot as i32 + delta).clamp(min as i32, max as i32) as u32;
                        this.app.update(cx, |app, cx| app.save_settings(next, cx));
                    }
                };
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(TEXT_BODY).font_weight(FontWeight::MEDIUM).child(name))
                    .child(stepper(
                        id,
                        format!("{value} {unit}"),
                        cx.listener(change(-1)),
                        cx.listener(change(1)),
                    ))
            }))
            .child(muted(if signed_in {
                "Saved to your account, so every device uses the same lengths."
            } else {
                "Saved on this computer. Sign in to keep them in your account."
            }).text_size(TEXT_CAPTION));

        let account_card = card()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(div().text_size(TEXT_HEADING).child("Account"))
            .child(muted(match (&email, signed_in) {
                (Some(e), _) => format!("Signed in as {e}"),
                (None, true) => "Signed in".to_string(),
                (None, false) => "Not signed in. The timer works offline; sign in to sync and see stats.".to_string(),
            }))
            .child(div().flex().gap(px(12.)).child(if signed_in {
                secondary_button("sign-out", "Sign out")
                    .on_click(cx.listener(|this, _, _, cx| this.app.update(cx, |app, cx| app.sign_out(cx))))
            } else {
                primary_button("sign-in", if signing_in { "Waiting for browser…" } else { "Sign in" })
                    .on_click(cx.listener(|this, _, _, cx| this.app.update(cx, |app, cx| app.sign_in(cx))))
            }));

        let sync_card = card()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().text_size(TEXT_HEADING).child("Sync"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(muted(match unsynced {
                        0 => "All sessions are synced.".to_string(),
                        1 => "You have 1 unsynced session".to_string(),
                        n => format!("You have {n} unsynced sessions"),
                    }))
                    .when(unsynced > 0, |d| {
                        d.child(primary_button("settings-sync", "Sync").on_click(cx.listener(
                            |this, _, _, cx| this.app.update(cx, |app, cx| app.sync_outbox(cx)),
                        )))
                    }),
            )
            .when(rejected > 0, |d| {
                d.child(info_row(
                    "Rejected",
                    format!("{rejected} session(s) the server refused; kept in rejected.json"),
                ))
            })
            .child(info_row("Server", api_url))
            .child(info_row("Local data", data_dir))
            .child(info_row("Display", backend.to_string()));

        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(eyebrow("Settings"))
                    .child(page_title("Make it yours")),
            )
            .children(self.sync_banner(cx))
            .child(timer_card)
            .child(account_card)
            .child(sync_card)
    }
}

fn info_row(name: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .gap(px(12.))
        .text_size(TEXT_CAPTION)
        .child(div().w(px(96.)).text_color(driftwood()).child(name))
        .child(div().text_color(stone()).child(value))
}
