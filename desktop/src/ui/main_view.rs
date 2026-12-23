use std::time::Duration;

use gpui::{
    div, prelude::*, px, AnyElement, Context, Entity, FontWeight, SharedString, Subscription, Task,
    Window,
};

use crate::app::{now_ms, AppModel};
use crate::theme::*;
use crate::ui::projects::ProjectForm;
use crate::ui::text_input::TextInput;
use crate::ui::widgets::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Timer,
    Stats,
    Projects,
    Settings,
}

impl Route {
    const ALL: [Route; 4] = [Route::Timer, Route::Stats, Route::Projects, Route::Settings];

    fn label(self) -> &'static str {
        match self {
            Route::Timer => "Timer",
            Route::Stats => "Stats",
            Route::Projects => "Projects",
            Route::Settings => "Settings",
        }
    }
}

pub struct MainView {
    pub app: Entity<AppModel>,
    pub route: Route,
    pub description: Entity<TextInput>,
    /// Last run id the description field was filled from, so typing is not overwritten.
    pub description_run: Option<String>,
    pub phase_choice: Option<pomodoru::timer::Phase>,
    pub form: Option<ProjectForm>,
    ticker: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl MainView {
    pub fn new(app: Entity<AppModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let route = match std::env::var("POMODORU_SCREEN").as_deref() {
            Ok("stats") => Route::Stats,
            Ok("projects") => Route::Projects,
            Ok("settings") => Route::Settings,
            _ => Route::Timer,
        };
        let subscriptions = vec![
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.app.update(cx, |app, cx| app.refresh(cx));
                }
            }),
        ];
        Self {
            description: cx.new(|cx| TextInput::new("What are you working on? (optional)", cx)),
            description_run: None,
            phase_choice: None,
            form: None,
            app,
            route,
            ticker: None,
            _subscriptions: subscriptions,
        }
    }

    fn sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let unsynced = app.outbox.len();
        let mini_open = app.mini.is_some();
        let account = match (&app.cache.user, app.signed_in()) {
            (Some(user), true) => user.email.clone(),
            (None, true) => "Signed in".into(),
            (_, false) => "Not signed in".into(),
        };
        div()
            .w(SIDEBAR_WIDTH)
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .justify_between()
            .px(px(20.))
            .py(px(28.))
            .border_r_1()
            .border_color(parchment())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .px(px(12.))
                            .pb(px(28.))
                            .child(div().size(px(14.)).rounded(RADIUS_PILL).bg(flame()))
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(TEXT_HEADING)
                                    .text_color(ink())
                                    .child("Pomodoru"),
                            ),
                    )
                    .children(Route::ALL.into_iter().map(|route| {
                        let active = route == self.route;
                        div()
                            .id(SharedString::from(format!("nav-{}", route.label())))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .px(px(12.))
                            .py(px(10.))
                            .rounded(RADIUS_BUTTON)
                            .text_size(TEXT_BODY)
                            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                            .text_color(if active { ink() } else { stone() })
                            .when(active, |d| d.bg(paper()).shadow(shadow_sm()))
                            .when(!active, |d| d.hover(|s| s.bg(flame_wash()).text_color(ink())))
                            .cursor_pointer()
                            .child(
                                div()
                                    .w(px(3.))
                                    .h(px(16.))
                                    .rounded(RADIUS_PILL)
                                    .when(active, |d| d.bg(flame())),
                            )
                            .child(route.label())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.route = route;
                                cx.notify();
                            }))
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        secondary_button(
                            "mini-toggle",
                            if mini_open { "Close mini timer" } else { "Mini timer" },
                        )
                        .text_size(TEXT_CAPTION)
                        .flex()
                        .justify_center()
                        .on_click(cx.listener(|this, _, _, cx| {
                            crate::toggle_mini(this.app.clone(), cx);
                        })),
                    )
                    .when(unsynced > 0, |d| {
                        d.child(
                            div()
                                .px(px(4.))
                                .text_size(TEXT_CAPTION)
                                .text_color(flame())
                                .child(format!("{unsynced} unsynced")),
                        )
                    })
                    .child(
                        div()
                            .px(px(4.))
                            .text_size(TEXT_CAPTION)
                            .text_color(driftwood())
                            .truncate()
                            .child(account),
                    ),
            )
    }

    /// The "You have N unsynced sessions" strip, plus any network notice.
    pub fn sync_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let app = self.app.read(cx);
        let unsynced = app.outbox.len();
        let notice = app.notice.clone();
        if unsynced == 0 && notice.is_none() {
            return None;
        }
        let syncing = app.syncing;
        let signed_in = app.signed_in();
        Some(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .px(px(20.))
                .py(px(12.))
                .rounded(RADIUS_BUTTON)
                .bg(marigold())
                .text_size(TEXT_CAPTION)
                .text_color(ink())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .when(unsynced > 0, |d| {
                            d.child(div().font_weight(FontWeight::SEMIBOLD).child(format!(
                                "You have {unsynced} unsynced session{}",
                                if unsynced == 1 { "" } else { "s" }
                            )))
                        })
                        .when_some(notice, |d, n| d.child(div().text_color(stone()).child(n))),
                )
                .when(unsynced > 0 || !signed_in, |d| {
                    d.child(
                        primary_button(
                            "sync-now",
                            match (syncing, signed_in, unsynced > 0) {
                                (true, _, _) => "Syncing…",
                                (false, true, _) => "Sync",
                                (false, false, true) => "Sign in to sync",
                                (false, false, false) => "Sign in",
                            },
                        )
                            .py(px(8.))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.app.update(cx, |app, cx| {
                                    if signed_in {
                                        app.sync_outbox(cx)
                                    } else {
                                        app.sign_in(cx)
                                    }
                                })
                            })),
                    )
                })
                .into_any_element(),
        )
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.app.read(cx).timer.is_running();
        if running && self.ticker.is_none() {
            self.ticker = Some(ticker(self.app.clone(), window, cx));
        } else if !running {
            self.ticker = None;
        }
        let content = match self.route {
            Route::Timer => self.render_timer(window, cx).into_any_element(),
            Route::Stats => self.render_stats(cx).into_any_element(),
            Route::Projects => self.render_projects(window, cx).into_any_element(),
            Route::Settings => self.render_settings(cx).into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .bg(cream())
            .font_family(FONT_UI)
            .text_color(ink())
            .child(self.sidebar(cx))
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .px(px(40.))
                    .py(px(36.))
                    .child(div().w_full().max_w(px(1000.)).mx_auto().child(content)),
            )
    }
}

/// Re-renders the view on each countdown second while a run is running and the window is visible.
/// Remaining time is always computed from the clock at render; this only schedules the redraw.
pub fn ticker<V: 'static>(app: Entity<AppModel>, window: &mut Window, cx: &mut Context<V>) -> Task<()> {
    cx.spawn_in(window, async move |this, cx| loop {
        let wait = this
            .update_in(cx, |_, window, cx| {
                let timer = &app.read(cx).timer;
                if !timer.is_running() {
                    return None;
                }
                let remaining = pomodoru::timer::remaining_seconds(timer, now_ms());
                if window.is_visible() {
                    cx.notify();
                }
                let fraction = (remaining * 1000.0).rem_euclid(1000.0) as u64;
                Some(Duration::from_millis(fraction.max(30) + 5))
            })
            .ok()
            .flatten();
        let Some(wait) = wait else { break };
        cx.background_executor().timer(wait).await;
    })
}
