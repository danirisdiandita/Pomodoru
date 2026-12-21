use gpui::{div, prelude::*, px, Context, Entity, FontWeight, Subscription, Task, Window};
use pomodoru::timer::TimerState;

use crate::app::{countdown, phase_label, remaining_now, AppModel};
use crate::theme::*;
use crate::ui::main_view::ticker;

pub struct MiniView {
    app: Entity<AppModel>,
    ticker: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl MiniView {
    pub fn new(app: Entity<AppModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.app.update(cx, |app, cx| app.refresh(cx));
                }
            }),
        ];
        Self { app, ticker: None, _subscriptions: subscriptions }
    }
}

fn round_button(id: &'static str, glyph: &'static str, primary: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(RADIUS_PILL)
        .text_size(TEXT_BODY)
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .map(|d| {
            if primary {
                d.bg(flame()).text_color(paper()).hover(|s| s.bg(flame_hover()))
            } else {
                d.bg(paper()).border_1().border_color(bone()).text_color(ink()).hover(|s| s.border_color(flame()))
            }
        })
        .child(glyph)
}

impl Render for MiniView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let running = app.timer.is_running();
        if running && self.ticker.is_none() {
            self.ticker = Some(ticker(self.app.clone(), window, cx));
        } else if !running {
            self.ticker = None;
        }
        let app = self.app.read(cx);
        let settings = app.settings();
        let timer = app.timer.clone();
        let phase = timer.run().map(|r| r.phase).unwrap_or(app.suggested_phase());
        let project = timer
            .run()
            .and_then(|r| r.project_id.as_deref())
            .and_then(|id| app.project(id))
            .or(app.selected_project().filter(|_| matches!(timer, TimerState::Idle { .. })))
            .map(|p| p.name.clone());
        let caption = match (&timer, project) {
            (TimerState::Finished { .. }, _) => "Done. Click to continue".to_string(),
            (TimerState::Paused { .. }, _) => format!("{} · paused", phase_label(phase)),
            (_, Some(p)) if phase == pomodoru::timer::Phase::Focus => p,
            _ => phase_label(phase).to_string(),
        };

        let (glyph, primary) = match timer {
            TimerState::Running { .. } => ("❚❚", false),
            _ => ("▶", true),
        };
        let action = round_button("mini-main", glyph, primary).on_click(cx.listener(|this, _, _, cx| {
            this.app.update(cx, |app, cx| match app.timer {
                TimerState::Idle { .. } => {
                    let phase = app.suggested_phase();
                    app.start(phase, cx)
                }
                TimerState::Running { .. } => app.pause(cx),
                TimerState::Paused { .. } => app.resume(cx),
                TimerState::Finished { .. } => app.start_next(cx),
            })
        }));
        let open = round_button("mini-open", "↗", false).on_click(cx.listener(|this, _, _, cx| {
            if let Some(main) = this.app.read(cx).main_window {
                main.update(cx, |_, window, _| window.activate_window()).ok();
            }
        }));

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(18.))
            .bg(cream())
            .font_family(FONT_UI)
            .text_color(ink())
            .border_t_2()
            .border_color(if matches!(timer, TimerState::Finished { .. }) { flame() } else { cream() })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w(px(0.))
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .text_size(TEXT_COUNTDOWN_MINI)
                            .line_height(px(46.))
                            .child(countdown(remaining_now(&timer, &settings, phase))),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(stone())
                            .truncate()
                            .child(caption),
                    ),
            )
            .child(div().flex().gap(px(8.)).child(action).child(open))
    }
}
