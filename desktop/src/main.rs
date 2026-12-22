mod app;
#[cfg(target_os = "linux")]
mod instance;
mod notify;
mod platform;
mod theme;
mod tray;
mod ui;

use std::borrow::Cow;

#[cfg(target_os = "linux")]
use futures::StreamExt;

use gpui::{
    point, px, size, ActivationPolicy, App, AppContext, Bounds, Entity, Global, QuitMode, TitlebarOptions,
    WindowBounds, WindowKind, WindowOptions,
};
use pomodoru::store::Store;

use crate::app::AppModel;
use crate::platform::Backend;
use crate::ui::{main_view::MainView, mini::MiniView};

fn main() {
    let backend = platform::choose_backend();
    // ring instead of rustls' aws-lc default, which needs a C/CMake toolchain; the API is plain
    // HTTPS to a Worker, so post-quantum key exchange is not needed.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();

    let store = Store::from_env();
    #[cfg(target_os = "linux")]
    let launches = match instance::claim(store.dir()) {
        Ok(instance::Claim::Forwarded) => return,
        Ok(instance::Claim::First(listener)) => Some(instance::launches(listener)),
        Err(err) => {
            eprintln!("pomodoru: could not check for a running instance: {err}");
            None
        }
    };

    // The close handler below decides when to quit: not while the tray item is showing.
    let application = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    // Launching the app again from the Dock or Finder while it lives in the menu bar.
    application.on_reopen(|cx| {
        if let Some(app) = cx.try_global::<MainApp>().map(|g| g.0.clone()) {
            show_main(app, cx);
        }
    });
    application.run(move |cx: &mut App| {
        let fonts: Vec<Cow<'static, [u8]>> = vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Medium.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Inter-SemiBold.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Bold.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Fraunces-Regular.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/Fraunces-SemiBold.ttf")),
        ];
        if let Err(err) = cx.text_system().add_fonts(fonts) {
            eprintln!("pomodoru: could not load fonts: {err:#}");
        }
        ui::text_input::bind_keys(cx);

        let app = cx.new(|cx| AppModel::new(store, backend, cx));
        cx.set_global(MainApp(app.clone()));
        open_main(app.clone(), cx);
        tray::install(app.clone(), cx);
        #[cfg(target_os = "linux")]
        if let Some(mut launches) = launches {
            let app = app.clone();
            cx.spawn(async move |cx| {
                while launches.next().await.is_some() {
                    cx.update(|cx| show_main(app.clone(), cx));
                }
            })
            .detach();
        }
        if std::env::var("POMODORU_MINI").as_deref() == Ok("1") {
            toggle_mini(app.clone(), cx);
        }

        let closed = app.clone();
        cx.on_window_closed(move |cx, id| {
            let (main, mini) = {
                let app = closed.read(cx);
                (app.main_window, app.mini)
            };
            if main.is_some_and(|w| w.window_id() == id) {
                // The app keeps running in the tray, and on macOS drops its Dock icon.
                if tray::is_shown(cx) {
                    closed.update(cx, |app, cx| {
                        app.main_window = None;
                        cx.notify();
                    });
                    cx.set_activation_policy(ActivationPolicy::Accessory);
                } else {
                    cx.quit();
                }
            } else if mini.is_some_and(|w| w.window_id() == id) {
                closed.update(cx, |app, cx| {
                    app.mini = None;
                    cx.notify();
                });
            }
        })
        .detach();
        cx.activate(true);
    });
}

struct MainApp(Entity<AppModel>);
impl Global for MainApp {}

/// Brings the main window forward, reopening it (and the Dock icon) if it was closed.
pub fn show_main(app: Entity<AppModel>, cx: &mut App) {
    match app.read(cx).main_window {
        Some(main) => {
            main.update(cx, |_, window, _| window.activate_window()).ok();
        }
        None => {
            cx.set_activation_policy(ActivationPolicy::Regular);
            open_main(app, cx);
        }
    }
    cx.activate(true);
}

fn open_main(app: Entity<AppModel>, cx: &mut App) {
    let (w, h) = theme::MAIN_WINDOW;
    let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
    let task = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Pomodoru".into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(theme::MAIN_WINDOW_MIN.0), px(theme::MAIN_WINDOW_MIN.1))),
            app_id: Some("pomodoru".into()),
            ..Default::default()
        },
        {
            let app = app.clone();
            move |window, cx| cx.new(|cx| MainView::new(app, window, cx))
        },
    );
    cx.spawn(async move |cx| match task.await {
        Ok(handle) => cx.update(|cx| {
            app.update(cx, |app, _| app.main_window = Some(handle.into()));
        }),
        Err(err) => eprintln!("pomodoru: could not open the main window: {err:#}"),
    })
    .detach();
}

/// Opens or closes the always-on-top mini timer.
pub fn toggle_mini(app: Entity<AppModel>, cx: &mut App) {
    if let Some(mini) = app.read(cx).mini {
        mini.update(cx, |_, window, _| window.remove_window()).ok();
        app.update(cx, |app, cx| {
            app.mini = None;
            cx.notify();
        });
        return;
    }
    let backend = app.read(cx).backend;
    let (w, h) = theme::MINI_WINDOW;
    let display = cx.primary_display().map(|d| d.bounds());
    let origin = display
        .map(|d| point(d.origin.x + d.size.width - px(w + 32.), d.origin.y + px(64.)))
        .unwrap_or(point(px(64.), px(64.)));
    let options = move |kind: WindowKind| WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin,
            size: size(px(w), px(h)),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some("Pomodoru mini".into()),
            ..Default::default()
        }),
        kind,
        is_resizable: false,
        is_minimizable: false,
        app_id: Some("pomodoru".into()),
        ..Default::default()
    };
    let build = {
        let app = app.clone();
        move |window: &mut gpui::Window, cx: &mut App| cx.new(|cx| MiniView::new(app, window, cx))
    };
    let first = match backend {
        Backend::X11 => cx.open_window(options(WindowKind::Normal), build.clone()),
        #[cfg(target_os = "linux")]
        Backend::Wayland => cx.open_window(options(layer_shell_kind()), build.clone()),
        #[cfg(not(target_os = "linux"))]
        Backend::Wayland => cx.open_window(options(WindowKind::Normal), build.clone()),
        // A pop-up window sits at a level above every normal window.
        Backend::Mac => cx.open_window(options(WindowKind::PopUp), build.clone()),
    };
    cx.spawn(async move |cx| {
        let handle = match first.await {
            Ok(handle) => handle,
            // GNOME has no layer-shell: fall back to a normal window, which cannot stay on top.
            Err(err) if backend == Backend::Wayland => {
                eprintln!("pomodoru: layer-shell unavailable ({err:#}); mini timer opens as a normal window");
                match cx.update(|cx| cx.open_window(options(WindowKind::Normal), build)).await {
                    Ok(handle) => handle,
                    Err(err) => return eprintln!("pomodoru: could not open the mini timer: {err:#}"),
                }
            }
            Err(err) => return eprintln!("pomodoru: could not open the mini timer: {err:#}"),
        };
        cx.update(|cx| {
            if backend == Backend::X11 {
                handle
                    .update(cx, |_, window, _| {
                        if let Err(err) = platform::keep_above(window) {
                            eprintln!("pomodoru: could not keep the mini timer on top: {err}");
                        }
                    })
                    .ok();
            }
            app.update(cx, |app, cx| {
                app.mini = Some(handle.into());
                cx.notify();
            });
        });
    })
    .detach();
}

#[cfg(target_os = "linux")]
fn layer_shell_kind() -> WindowKind {
    use gpui::layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions};
    WindowKind::LayerShell(LayerShellOptions {
        namespace: "pomodoru-mini".into(),
        layer: Layer::Overlay,
        anchor: Anchor::TOP | Anchor::RIGHT,
        margin: Some((px(64.), px(32.), px(0.), px(0.))),
        keyboard_interactivity: KeyboardInteractivity::None,
        ..Default::default()
    })
}
