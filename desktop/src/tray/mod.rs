//! The tray item: the countdown next to a tomato icon, with a menu to drive the timer.
//! macOS shows it in the menu bar (`mac.rs`). Linux registers a StatusNotifierItem (`linux.rs`),
//! which GNOME shows only with an AppIndicator extension, as Ubuntu ships by default.

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod item;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod item;

use std::time::Duration;

use futures::channel::mpsc::{unbounded, UnboundedReceiver};
use futures::StreamExt;
use gpui::{App, AppContext, Context, Entity, Global, Subscription, Task};
use pomodoru::timer::{remaining_seconds, Phase, TimerState};

use crate::app::{countdown, now_ms, phase_label, AppModel};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle,
    Stop,
    Open,
    Mini,
    Quit,
}

/// What the tray shows for one timer state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// Text next to the icon; empty shows the icon alone.
    pub label: String,
    pub toggle: String,
    pub stop_enabled: bool,
}

impl View {
    pub fn of(timer: &TimerState, next: Phase, now: i64) -> Self {
        let start = format!("Start {}", phase_label(next).to_lowercase());
        let left = || countdown(remaining_seconds(timer, now));
        let (toggle, label) = match timer {
            TimerState::Idle { .. } => (start, String::new()),
            TimerState::Running { .. } => ("Pause".into(), left()),
            TimerState::Paused { .. } => ("Resume".into(), format!("❚❚ {}", left())),
            TimerState::Finished { .. } => (start, "Done".into()),
        };
        Self {
            label,
            toggle,
            stop_enabled: matches!(timer, TimerState::Running { .. } | TimerState::Paused { .. }),
        }
    }
}

struct TrayGlobal(#[allow(dead_code)] Entity<Tray>);
impl Global for TrayGlobal {}

/// Whether a tray item is showing, so closing the main window can leave the app running in it.
pub fn is_shown(cx: &App) -> bool {
    cx.has_global::<TrayGlobal>()
}

pub fn install(app: Entity<AppModel>, cx: &mut App) {
    let (actions, received) = unbounded();
    cx.spawn(async move |cx| match item::create(actions).await {
        Ok(item) => cx.update(|cx| {
            let tray = cx.new(|cx| Tray::new(app, item, received, cx));
            cx.set_global(TrayGlobal(tray));
        }),
        Err(err) => eprintln!("pomodoru: could not add the tray item: {err}"),
    })
    .detach();
}

struct Tray {
    app: Entity<AppModel>,
    item: item::Item,
    shown: Option<View>,
    ticker: Option<Task<()>>,
    _actions: Task<()>,
    _subscription: Subscription,
}

impl Tray {
    fn new(
        app: Entity<AppModel>,
        item: item::Item,
        mut received: UnboundedReceiver<Action>,
        cx: &mut Context<Self>,
    ) -> Self {
        let actions = cx.spawn(async move |this, cx| {
            while let Some(action) = received.next().await {
                if this.update(cx, |this, cx| this.on_action(action, cx)).is_err() {
                    break;
                }
            }
        });
        let subscription = cx.observe(&app, |this, _, cx| this.sync(cx));
        let mut this = Self {
            app,
            item,
            shown: None,
            ticker: None,
            _actions: actions,
            _subscription: subscription,
        };
        this.sync(cx);
        this
    }

    fn on_action(&mut self, action: Action, cx: &mut Context<Self>) {
        match action {
            Action::Toggle => self.app.update(cx, |app, cx| match app.timer {
                TimerState::Idle { .. } => {
                    let phase = app.suggested_phase();
                    app.start(phase, cx)
                }
                TimerState::Running { .. } => app.pause(cx),
                TimerState::Paused { .. } => app.resume(cx),
                TimerState::Finished { .. } => app.start_next(cx),
            }),
            Action::Stop => self.app.update(cx, |app, cx| app.stop(cx)),
            Action::Open => crate::show_main(self.app.clone(), cx),
            Action::Mini => crate::toggle_mini(self.app.clone(), cx),
            Action::Quit => cx.quit(),
        }
    }

    /// Brings the item in line with the timer, and ticks once a second while it runs.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let view = View::of(&app.timer, app.suggested_phase(), now_ms());
        let running = app.timer.is_running();
        if self.shown.as_ref() != Some(&view) {
            self.item.show(&view, cx);
            self.shown = Some(view);
        }

        if !running {
            self.ticker = None;
        } else if self.ticker.is_none() {
            self.ticker = Some(cx.spawn(async move |this, cx| loop {
                let wait = this
                    .update(cx, |this, cx| {
                        this.sync(cx);
                        let remaining = remaining_seconds(&this.app.read(cx).timer, now_ms());
                        let fraction = (remaining * 1000.0).rem_euclid(1000.0) as u64;
                        Duration::from_millis(fraction.max(30) + 5)
                    })
                    .ok();
                let Some(wait) = wait else { break };
                cx.background_executor().timer(wait).await;
            }));
        }
    }
}

/// A tomato silhouette: a round body and a leaf, as alpha over `SIZE` x `SIZE` pixels.
fn tomato_alpha<const SIZE: usize>() -> Vec<u8> {
    let scale = SIZE as f32 / 36.0;
    let mut alpha = vec![0u8; SIZE * SIZE];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = ((x as f32 + 0.5) / scale - 18.0, (y as f32 + 0.5) / scale);
            let body = dx.hypot(dy - 21.0) <= 13.0;
            let leaf = (dy - 6.0).abs() <= 2.0 && dx.abs() <= 8.0 - (dy - 6.0).abs() * 2.0;
            let stem = dx.abs() <= 1.5 && (2.0..=8.0).contains(&dy);
            if body || leaf || stem {
                alpha[y * SIZE + x] = 255;
            }
        }
    }
    alpha
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_follows_the_timer() {
        use pomodoru::timer::{reduce, TimerEvent};
        let idle = TimerState::initial(0);
        let start = TimerEvent::Start {
            at: 0,
            id: "run".into(),
            phase: Phase::Focus,
            project_id: Some("p".into()),
            planned_seconds: 1500,
        };
        let running = reduce(&idle, start).state;
        let paused = reduce(&running, TimerEvent::Pause { at: 60_000 }).state;
        let finished = reduce(&running, TimerEvent::Tick { at: 1_500_000 }).state;
        let view = |timer: &TimerState, now| View::of(timer, Phase::ShortBreak, now);

        assert_eq!(view(&idle, 0), View { label: "".into(), toggle: "Start short break".into(), stop_enabled: false });
        assert_eq!(view(&running, 500), View { label: "25:00".into(), toggle: "Pause".into(), stop_enabled: true });
        assert_eq!(view(&running, 61_000), View { label: "23:59".into(), toggle: "Pause".into(), stop_enabled: true });
        assert_eq!(view(&paused, 999_000), View { label: "❚❚ 24:00".into(), toggle: "Resume".into(), stop_enabled: true });
        assert_eq!(view(&finished, 1_500_000), View { label: "Done".into(), toggle: "Start short break".into(), stop_enabled: false });
    }

    #[test]
    fn tomato_is_drawn_inside_the_square() {
        let alpha = tomato_alpha::<36>();
        assert_eq!(alpha.len(), 36 * 36);
        assert_eq!(alpha[0], 0, "corner is transparent");
        assert_eq!(alpha[21 * 36 + 18], 255, "body centre is filled");
    }
}
