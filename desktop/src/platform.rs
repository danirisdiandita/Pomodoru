//! Windowing choices. macOS needs none. On Linux, GNOME's Wayland compositor (mutter) offers
//! clients no way to keep a window above others: no wlr-layer-shell and no always-on-top request.
//! Through XWayland, mutter honours `_NET_WM_STATE_ABOVE`. So the app runs on X11 when a DISPLAY exists, unless
//! `POMODORU_WAYLAND=1`, where the mini timer uses layer-shell on compositors that have it.

use std::ffi::OsString;
use std::sync::OnceLock;

use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

static WAYLAND_DISPLAY: OnceLock<Option<OsString>> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Mac,
    X11,
    Wayland,
}

/// Call first thing in `main`, before gpui reads the environment.
pub fn choose_backend() -> Backend {
    if cfg!(target_os = "macos") {
        return Backend::Mac;
    }
    let wayland = std::env::var_os("WAYLAND_DISPLAY");
    WAYLAND_DISPLAY.get_or_init(|| wayland.clone());
    let force_wayland = std::env::var("POMODORU_WAYLAND").as_deref() == Ok("1");
    if wayland.is_some() && (force_wayland || std::env::var_os("DISPLAY").is_none()) {
        return Backend::Wayland;
    }
    if wayland.is_some() {
        // Single-threaded here: gpui has not started.
        std::env::remove_var("WAYLAND_DISPLAY");
    }
    Backend::X11
}

/// Opens a URL in the user's browser with the session's original environment.
pub fn open_url(url: &str) {
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let mut command = std::process::Command::new(opener);
    command.arg(url);
    if let Some(Some(display)) = WAYLAND_DISPLAY.get() {
        command.env("WAYLAND_DISPLAY", display);
    }
    if let Err(err) = command.spawn() {
        eprintln!("pomodoru: could not open {url}: {err}");
    }
}

/// Asks the X11 window manager to keep `window` above normal windows (EWMH `_NET_WM_STATE_ABOVE`).
pub fn keep_above(window: &Window) -> Result<(), String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt, EventMask};

    let handle = HasWindowHandle::window_handle(window).map_err(|e| e.to_string())?;
    let xid = match handle.as_raw() {
        RawWindowHandle::Xcb(h) => h.window.get(),
        RawWindowHandle::Xlib(h) => h.window as u32,
        other => return Err(format!("not an X11 window: {other:?}")),
    };
    let (conn, screen) = x11rb::connect(None).map_err(|e| e.to_string())?;
    let root = conn.setup().roots[screen].root;
    let atom = |name: &[u8]| -> Result<u32, String> {
        Ok(conn
            .intern_atom(false, name)
            .map_err(|e| e.to_string())?
            .reply()
            .map_err(|e| e.to_string())?
            .atom)
    };
    let (state, above) = (atom(b"_NET_WM_STATE")?, atom(b"_NET_WM_STATE_ABOVE")?);
    const NET_WM_STATE_ADD: u32 = 1;
    const SOURCE_APPLICATION: u32 = 1;
    let event = ClientMessageEvent::new(32, xid, state, [NET_WM_STATE_ADD, above, 0, SOURCE_APPLICATION, 0]);
    conn.send_event(
        false,
        root,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
        event,
    )
    .map_err(|e| e.to_string())?;
    conn.flush().map_err(|e| e.to_string())?;
    Ok(())
}
