use gpui::{div, prelude::*, px, Context, SharedString, Window};
use pomodoru::timer::{Phase, TimerState};

use crate::app::{countdown, phase_label, remaining_now};
use crate::theme::*;
use crate::ui::main_view::MainView;
use crate::ui::widgets::*;

const PHASES: [Phase; 3] = [Phase::Focus, Phase::ShortBreak, Phase::LongBreak];

impl MainView {
    pub fn render_timer(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.app.read(cx).timer.run().cloned();
        if current.as_ref().map(|r| &r.id) != self.description_run.as_ref() {
            self.description_run = current.as_ref().map(|r| r.id.clone());
            let text = current.and_then(|r| r.description).unwrap_or_default();
            self.description.update(cx, |input, cx| input.set_text(text, cx));
        }
        let app = self.app.read(cx);
        let settings = app.settings();
        let timer = app.timer.clone();
        let suggested = app.suggested_phase();
        let selected_project = app.selected_project().map(|p| p.id.clone());
        let projects: Vec<(String, String)> = app
            .active_projects()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();

        let run = timer.run().cloned();

        let idle = matches!(timer, TimerState::Idle { .. });
        let phase = match &run {
            Some(run) => run.phase,
            None => self.phase_choice.unwrap_or(suggested),
        };
        let run_project = run
            .as_ref()
            .and_then(|r| r.project_id.as_deref())
            .and_then(|id| app.project(id))
            .map(|p| p.name.clone());
        let remaining = remaining_now(&timer, &settings, phase);
        let every = settings.long_break_every.max(1);
        let done_in_cycle = match &timer {
            TimerState::Idle { completed_focus_count, .. } => *completed_focus_count,
            TimerState::Finished { run, .. } if run.phase == Phase::Focus => run.completed_focus_count + 1,
            _ => run.as_ref().map(|r| r.completed_focus_count).unwrap_or(0),
        } % every;
        let done_in_cycle = if done_in_cycle == 0 && !idle && phase == Phase::LongBreak {
            every
        } else {
            done_in_cycle
        };

        let status_line = match &timer {
            TimerState::Idle { .. } => format!("Up next · {}", phase_label(phase)),
            TimerState::Running { .. } => phase_label(phase).to_string(),
            TimerState::Paused { .. } => format!("{} · paused", phase_label(phase)),
            TimerState::Finished { .. } => match phase {
                Phase::Focus => "Focus complete".to_string(),
                _ => "Break over".to_string(),
            },
        };
        let headline = match (&timer, &run_project) {
            (TimerState::Finished { .. }, _) => match suggested_after(&timer, &settings) {
                Some(next) => format!("Ready for a {}?", phase_label(next).to_lowercase()),
                None => "Ready?".into(),
            },
            (_, Some(name)) => name.clone(),
            (TimerState::Idle { .. }, _) if phase == Phase::Focus => "Pick a project and start".into(),
            _ => "Take a breather".into(),
        };

        let controls = self.controls(&timer, phase, cx);

        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .max_w(px(760.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(eyebrow("Timer"))
                    .child(page_title(headline)),
            )
            .children(self.sync_banner(cx))
            .child(
                card()
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .when(idle, |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .child(label("Project"))
                                .child(if projects.is_empty() {
                                    muted("No projects yet. Create one on the Projects screen.")
                                        .into_any_element()
                                } else {
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(px(8.))
                                        .children(projects.into_iter().map(|(id, name)| {
                                            let selected = selected_project.as_deref() == Some(id.as_str());
                                            pill(SharedString::from(format!("project-{id}")), name, selected)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    let id = id.clone();
                                                    this.app.update(cx, |app, cx| app.select_project(id, cx));
                                                }))
                                        }))
                                        .into_any_element()
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .child(label("Phase"))
                                .child(div().flex().gap(px(8.)).children(PHASES.into_iter().map(|p| {
                                    let text = if p == suggested {
                                        format!("{} · suggested", phase_label(p))
                                    } else {
                                        phase_label(p).to_string()
                                    };
                                    pill(SharedString::from(format!("phase-{p:?}")), text, p == phase)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.phase_choice = Some(p);
                                            cx.notify();
                                        }))
                                }))),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(4.))
                            .py(px(12.))
                            .child(eyebrow(status_line))
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(TEXT_COUNTDOWN)
                                    .line_height(px(128.))
                                    .text_color(if matches!(timer, TimerState::Paused { .. }) {
                                        smoke()
                                    } else {
                                        ink()
                                    })
                                    .child(countdown(remaining)),
                            )
                            .child(
                                div().flex().gap(px(8.)).pt(px(4.)).children((0..every).map(|i| {
                                    div()
                                        .size(px(10.))
                                        .rounded(RADIUS_PILL)
                                        .bg(if i < done_in_cycle { flame() } else { parchment() })
                                })),
                            ),
                    )
                    .child(controls)
                    .when(run.as_ref().is_some_and(|r| r.phase == Phase::Focus), |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .child(label("Session note"))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(12.))
                                        .child(div().flex_1().child(self.description.clone()))
                                        .child(secondary_button("save-note", "Save note").on_click(
                                            cx.listener(|this, _, _, cx| {
                                                let text = this.description.read(cx).text();
                                                this.app.update(cx, |app, cx| app.describe(text, cx));
                                            }),
                                        )),
                                ),
                        )
                    }),
            )
            .child(muted(format!(
                "Focus {}m · short break {}m · long break {}m after every {} focus sessions",
                settings.focus_minutes,
                settings.short_break_minutes,
                settings.long_break_minutes,
                settings.long_break_every
            )).text_size(TEXT_CAPTION))
    }

    fn controls(&self, timer: &TimerState, phase: Phase, cx: &mut Context<Self>) -> impl IntoElement {
        let row = div().flex().justify_center().gap(px(12.));
        match timer {
            TimerState::Idle { .. } => row.child(
                primary_button("start", format!("Start {}", phase_label(phase).to_lowercase()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.phase_choice = None;
                        this.app.update(cx, |app, cx| app.start(phase, cx));
                    })),
            ),
            TimerState::Running { .. } => row
                .child(primary_button("pause", "Pause").on_click(
                    cx.listener(|this, _, _, cx| this.app.update(cx, |app, cx| app.pause(cx))),
                ))
                .child(secondary_button("stop", "Stop").on_click(
                    cx.listener(|this, _, _, cx| this.app.update(cx, |app, cx| app.stop(cx))),
                )),
            TimerState::Paused { .. } => row
                .child(primary_button("resume", "Resume").on_click(
                    cx.listener(|this, _, _, cx| this.app.update(cx, |app, cx| app.resume(cx))),
                ))
                .child(secondary_button("stop", "Stop").on_click(
                    cx.listener(|this, _, _, cx| this.app.update(cx, |app, cx| app.stop(cx))),
                )),
            TimerState::Finished { .. } => {
                let next = suggested_after(timer, &self.app.read(cx).settings()).unwrap_or(Phase::Focus);
                row.child(
                    primary_button("start-next", format!("Start {}", phase_label(next).to_lowercase()))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.update(cx, |app, cx| app.start_next(cx))
                        })),
                )
                .child(secondary_button("ack", "Not now").on_click(cx.listener(|this, _, _, cx| {
                    this.app.update(cx, |app, cx| app.acknowledge(cx))
                })))
            }
        }
    }
}

/// What `start_next` would start from a finished state.
pub fn suggested_after(timer: &TimerState, settings: &pomodoru::model::TimerSettings) -> Option<Phase> {
    let TimerState::Finished { .. } = timer else { return None };
    let idle = pomodoru::timer::reduce(timer, pomodoru::timer::TimerEvent::Acknowledge { at: timer.updated_at() }).state;
    Some(pomodoru::timer::next_phase(&idle, settings))
}
