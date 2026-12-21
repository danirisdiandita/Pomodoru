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
    let result = notify_rust::Notification::new()
        .appname("Pomodoru")
        .summary(summary)
        .body(&body)
        .icon("alarm-symbolic")
        .sound_name("complete")
        .urgency(notify_rust::Urgency::Normal)
        .show();
    if let Err(err) = result {
        eprintln!("pomodoru: notification failed: {err}");
    }
}
