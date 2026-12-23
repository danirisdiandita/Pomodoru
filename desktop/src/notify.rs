use pomodoru::timer::Phase;

/// Posts the end-of-run notification. GNOME Shell plays the freedesktop `complete` sound for the
/// `sound-name` hint. Blocks on D-Bus, so call it off the UI thread.
pub fn run_finished(phase: Phase, project: Option<String>) {
    let (summary, body) = match phase {
        Phase::Focus => (
            "Focus done",
            match project {
                Some(name) => format!("Nice work on {name}. Click Start when you're ready for a break."),
                None => "Click Start when you're ready for a break.".to_string(),
            },
        ),
        Phase::ShortBreak | Phase::LongBreak => {
            ("Break over", "Click Start when you're ready to focus.".to_string())
        }
    };
    let mut notification = notify_rust::Notification::new();
    notification.appname("Pomodoru").summary(summary).body(&body);
    #[cfg(target_os = "macos")]
    notification.sound_name("Glass");
    #[cfg(not(target_os = "macos"))]
    notification
        .icon("alarm-symbolic")
        .sound_name("complete")
        .urgency(notify_rust::Urgency::Normal);
    let result = notification.show();
    if let Err(err) = result {
        eprintln!("pomodoru: notification failed: {err}");
    }
}

/// Tells the user to sign in again: the window may be closed, so the in-app banner alone is easy to miss.
pub fn session_expired() {
    let result = notify_rust::Notification::new()
        .appname("Pomodoru")
        .summary("Session expired")
        .body("Sign in again to keep your timer and sessions in sync.")
        .show();
    if let Err(err) = result {
        eprintln!("pomodoru: notification failed: {err}");
    }
}
