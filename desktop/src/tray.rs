//! macOS menu bar item: the countdown next to a tomato icon, with a menu to drive the timer.

use std::time::Duration;

use futures::StreamExt;
use gpui::{App, AppContext, Context, Entity, Global, Subscription, Task};
use pomodoru::timer::{remaining_seconds, TimerState};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::app::{countdown, now_ms, phase_label, AppModel};

const TOGGLE: &str = "toggle";
const STOP: &str = "stop";
const OPEN: &str = "open";
const MINI: &str = "mini";
const QUIT: &str = "quit";

struct TrayGlobal(#[allow(dead_code)] Entity<Tray>);
impl Global for TrayGlobal {}

pub struct Tray {
    app: Entity<AppModel>,
    icon: TrayIcon,
    toggle: MenuItem,
    stop: MenuItem,
    title: String,
    ticker: Option<Task<()>>,
    _menu_events: Task<()>,
    _subscription: Subscription,
}

pub fn install(app: Entity<AppModel>, cx: &mut App) {
    let toggle = MenuItem::with_id(TOGGLE, "Start focus", true, None);
    let stop = MenuItem::with_id(STOP, "Stop", false, None);
    let menu = Menu::new();
    let built = menu
        .append_items(&[
            &toggle,
            &stop,
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(OPEN, "Open Pomodoru", true, None),
            &MenuItem::with_id(MINI, "Mini timer", true, None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(QUIT, "Quit Pomodoru", true, None),
        ])
        .map_err(|e| e.to_string())
        .and_then(|()| {
            TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_icon(tomato())
                .with_icon_as_template(true)
                .with_tooltip("Pomodoru")
                .build()
                .map_err(|e| e.to_string())
        });
    match built {
        Ok(icon) => {
            let tray = cx.new(|cx| Tray::new(app, icon, toggle, stop, cx));
            cx.set_global(TrayGlobal(tray));
        }
        Err(err) => eprintln!("pomodoru: could not add the menu bar item: {err}"),
    }
}

impl Tray {
    fn new(app: Entity<AppModel>, icon: TrayIcon, toggle: MenuItem, stop: MenuItem, cx: &mut Context<Self>) -> Self {
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let _ = tx.unbounded_send(event);
        }));
        let menu_events = cx.spawn(async move |this, cx| {
            while let Some(event) = rx.next().await {
                if this.update(cx, |this, cx| this.on_menu(event.id.as_ref(), cx)).is_err() {
                    break;
                }
            }
        });

        let subscription = cx.observe(&app, |this, _, cx| this.sync(cx));
        let mut this = Self {
            app,
            icon,
            toggle,
            stop,
            title: String::new(),
            ticker: None,
            _menu_events: menu_events,
            _subscription: subscription,
        };
        this.sync(cx);
        this
    }

    fn on_menu(&mut self, id: &str, cx: &mut Context<Self>) {
        match id {
            TOGGLE => self.app.update(cx, |app, cx| match app.timer {
                TimerState::Idle { .. } => {
                    let phase = app.suggested_phase();
                    app.start(phase, cx)
                }
                TimerState::Running { .. } => app.pause(cx),
                TimerState::Paused { .. } => app.resume(cx),
                TimerState::Finished { .. } => app.start_next(cx),
            }),
            STOP => self.app.update(cx, |app, cx| app.stop(cx)),
            OPEN => {
                if let Some(main) = self.app.read(cx).main_window {
                    main.update(cx, |_, window, _| window.activate_window()).ok();
                }
                cx.activate(true);
            }
            MINI => crate::toggle_mini(self.app.clone(), cx),
            QUIT => cx.quit(),
            _ => {}
        }
    }

    /// Brings the title and menu in line with the timer, and ticks once a second while it runs.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let timer = &app.timer;
        let next = phase_label(app.suggested_phase());
        let (toggle, title) = match timer {
            TimerState::Idle { .. } => (format!("Start {}", next.to_lowercase()), String::new()),
            TimerState::Running { .. } => ("Pause".into(), countdown(remaining_seconds(timer, now_ms()))),
            TimerState::Paused { .. } => {
                ("Resume".into(), format!("❚❚ {}", countdown(remaining_seconds(timer, now_ms()))))
            }
            TimerState::Finished { .. } => (format!("Start {}", next.to_lowercase()), "Done".into()),
        };
        let running = timer.is_running();
        self.toggle.set_text(toggle);
        self.stop
            .set_enabled(matches!(timer, TimerState::Running { .. } | TimerState::Paused { .. }));
        if title != self.title {
            self.icon.set_title((!title.is_empty()).then_some(&title));
            self.title = title;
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

/// A 36 px template image (macOS tints it for light and dark menu bars): a round body and a leaf.
fn tomato() -> Icon {
    const SIZE: usize = 36;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (dx, dy) = (x as f32 + 0.5 - 18.0, y as f32 + 0.5);
            let body = dx.hypot(dy - 21.0) <= 13.0;
            let leaf = (dy - 6.0).abs() <= 2.0 && dx.abs() <= 8.0 - (dy - 6.0).abs() * 2.0;
            let stem = dx.abs() <= 1.5 && (2.0..=8.0).contains(&dy);
            if body || leaf || stem {
                rgba[(y * SIZE + x) * 4 + 3] = 255;
            }
        }
    }
    Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).expect("buffer is SIZE x SIZE")
}
