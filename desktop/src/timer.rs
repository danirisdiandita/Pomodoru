//! 1:1 port of `packages/shared/src/timer.ts`. The UI only changes the timer through `reduce`.

use serde::{Deserialize, Serialize};

use crate::model::{EpochMs, FocusSessionInput, Id, SessionStatus, TimerSettings};

/// An abandoned focus run shorter than this is discarded rather than recorded.
pub const MIN_ABANDONED_SECONDS: i64 = 60;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub id: Id,
    pub phase: Phase,
    pub project_id: Option<Id>,
    pub started_at: EpochMs,
    pub planned_seconds: i64,
    /// Fractional: flooring on every pause would lose up to a second per pause.
    pub accumulated_seconds: f64,
    pub description: Option<String>,
    pub completed_focus_count: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "status", rename_all = "lowercase", rename_all_fields = "camelCase")]
pub enum TimerState {
    Idle {
        completed_focus_count: u32,
        last_phase: Option<Phase>,
        updated_at: EpochMs,
    },
    Running {
        run: Run,
        resumed_at: EpochMs,
        updated_at: EpochMs,
    },
    Paused {
        run: Run,
        updated_at: EpochMs,
    },
    Finished {
        run: Run,
        ended_at: EpochMs,
        updated_at: EpochMs,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum TimerEvent {
    Start {
        at: EpochMs,
        id: Id,
        phase: Phase,
        project_id: Option<Id>,
        planned_seconds: i64,
    },
    Pause { at: EpochMs },
    Resume { at: EpochMs },
    Tick { at: EpochMs },
    Stop { at: EpochMs },
    Acknowledge { at: EpochMs },
    Describe { at: EpochMs, text: Option<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimerResult {
    pub state: TimerState,
    pub session: Option<FocusSessionInput>,
}

impl TimerState {
    pub fn initial(now: EpochMs) -> Self {
        TimerState::Idle {
            completed_focus_count: 0,
            last_phase: None,
            updated_at: now,
        }
    }

    pub fn updated_at(&self) -> EpochMs {
        match self {
            TimerState::Idle { updated_at, .. }
            | TimerState::Running { updated_at, .. }
            | TimerState::Paused { updated_at, .. }
            | TimerState::Finished { updated_at, .. } => *updated_at,
        }
    }

    pub fn run(&self) -> Option<&Run> {
        match self {
            TimerState::Idle { .. } => None,
            TimerState::Running { run, .. }
            | TimerState::Paused { run, .. }
            | TimerState::Finished { run, .. } => Some(run),
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self, TimerState::Running { .. })
    }
}

pub fn elapsed_seconds(state: &TimerState, now: EpochMs) -> f64 {
    match state {
        TimerState::Idle { .. } => 0.0,
        TimerState::Running {
            run, resumed_at, ..
        } => (run.planned_seconds as f64)
            .min(run.accumulated_seconds + (now - resumed_at).max(0) as f64 / 1000.0),
        TimerState::Paused { run, .. } => (run.planned_seconds as f64).min(run.accumulated_seconds),
        TimerState::Finished { run, .. } => run.planned_seconds as f64,
    }
}

pub fn remaining_seconds(state: &TimerState, now: EpochMs) -> f64 {
    match state.run() {
        None => 0.0,
        Some(run) => run.planned_seconds as f64 - elapsed_seconds(state, now),
    }
}

/// The phase to suggest from an idle state. Any other state suggests focus.
pub fn next_phase(state: &TimerState, settings: &TimerSettings) -> Phase {
    let TimerState::Idle {
        completed_focus_count: count,
        last_phase: Some(Phase::Focus),
        ..
    } = state
    else {
        return Phase::Focus;
    };
    if *count > 0 && count % settings.long_break_every.max(1) == 0 {
        Phase::LongBreak
    } else {
        Phase::ShortBreak
    }
}

pub fn planned_seconds(phase: Phase, settings: &TimerSettings) -> i64 {
    let minutes = match phase {
        Phase::Focus => settings.focus_minutes,
        Phase::ShortBreak => settings.short_break_minutes,
        Phase::LongBreak => settings.long_break_minutes,
    };
    minutes as i64 * 60
}

pub fn reduce(state: &TimerState, event: TimerEvent) -> TimerResult {
    let unchanged = || TimerResult {
        state: state.clone(),
        session: None,
    };
    let to = |state: TimerState| TimerResult {
        state,
        session: None,
    };
    match (state, event) {
        (
            TimerState::Idle {
                completed_focus_count,
                ..
            },
            TimerEvent::Start {
                at,
                id,
                phase,
                project_id,
                planned_seconds,
            },
        ) => {
            let is_focus = phase == Phase::Focus;
            if planned_seconds <= 0 || (is_focus && project_id.is_none()) {
                return unchanged();
            }
            to(TimerState::Running {
                run: Run {
                    id,
                    phase,
                    project_id: if is_focus { project_id } else { None },
                    started_at: at,
                    planned_seconds,
                    accumulated_seconds: 0.0,
                    description: None,
                    completed_focus_count: *completed_focus_count,
                },
                resumed_at: at,
                updated_at: at,
            })
        }

        (TimerState::Running { run, .. }, TimerEvent::Pause { at }) => to(TimerState::Paused {
            run: Run {
                accumulated_seconds: elapsed_seconds(state, at),
                ..run.clone()
            },
            updated_at: at,
        }),
        (TimerState::Running { run, resumed_at, .. }, TimerEvent::Tick { at }) => {
            if remaining_seconds(state, at) > 0.0 {
                return unchanged();
            }
            let ended_at = (*resumed_at as f64
                + (run.planned_seconds as f64 - run.accumulated_seconds) * 1000.0)
                .round() as EpochMs;
            TimerResult {
                session: (run.phase == Phase::Focus).then(|| {
                    session_of(run, SessionStatus::Completed, run.planned_seconds, ended_at)
                }),
                state: TimerState::Finished {
                    run: run.clone(),
                    ended_at,
                    updated_at: at,
                },
            }
        }
        (TimerState::Running { run, .. }, TimerEvent::Stop { at })
        | (TimerState::Paused { run, .. }, TimerEvent::Stop { at }) => {
            let focused_seconds = elapsed_seconds(state, at).floor() as i64;
            let keep = run.phase == Phase::Focus && focused_seconds >= MIN_ABANDONED_SECONDS;
            TimerResult {
                state: idle_after(run, false, at),
                session: keep
                    .then(|| session_of(run, SessionStatus::Abandoned, focused_seconds, at)),
            }
        }
        (
            TimerState::Running {
                run, resumed_at, ..
            },
            TimerEvent::Describe { at, text },
        ) => to(TimerState::Running {
            run: Run {
                description: text,
                ..run.clone()
            },
            resumed_at: *resumed_at,
            updated_at: at,
        }),

        (TimerState::Paused { run, .. }, TimerEvent::Resume { at }) => to(TimerState::Running {
            run: run.clone(),
            resumed_at: at,
            updated_at: at,
        }),
        (TimerState::Paused { run, .. }, TimerEvent::Describe { at, text }) => {
            to(TimerState::Paused {
                run: Run {
                    description: text,
                    ..run.clone()
                },
                updated_at: at,
            })
        }

        (TimerState::Finished { run, .. }, TimerEvent::Acknowledge { at }) => {
            to(idle_after(run, true, at))
        }
        (TimerState::Finished { run, ended_at, .. }, TimerEvent::Describe { at, text }) => {
            let run = Run {
                description: text,
                ..run.clone()
            };
            // The session already left with the tick; re-emitting it under the same id lets sync overwrite it.
            let session = (run.phase == Phase::Focus).then(|| {
                session_of(&run, SessionStatus::Completed, run.planned_seconds, *ended_at)
            });
            TimerResult {
                state: TimerState::Finished {
                    run,
                    ended_at: *ended_at,
                    updated_at: at,
                },
                session,
            }
        }

        _ => unchanged(),
    }
}

fn idle_after(run: &Run, finished: bool, at: EpochMs) -> TimerState {
    let completed_focus_count = match run.phase {
        Phase::LongBreak => 0,
        Phase::Focus if finished => run.completed_focus_count + 1,
        _ => run.completed_focus_count,
    };
    TimerState::Idle {
        completed_focus_count,
        last_phase: Some(run.phase),
        updated_at: at,
    }
}

fn session_of(
    run: &Run,
    status: SessionStatus,
    focused_seconds: i64,
    ended_at: EpochMs,
) -> FocusSessionInput {
    FocusSessionInput {
        id: run.id.clone(),
        project_id: run.project_id.clone().unwrap_or_default(),
        started_at: run.started_at,
        ended_at,
        planned_seconds: run.planned_seconds,
        focused_seconds,
        status,
        description: run.description.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const RUN_ID: &str = "0b5e0a52-7f43-4c3e-9b7a-3f1f6d1c2a10";
    const PROJECT_ID: &str = "5d9a3c1e-2b4f-4a6d-8e7c-1a2b3c4d5e6f";
    const T0: EpochMs = 1_700_000_000_000;

    fn s(seconds: f64) -> EpochMs {
        T0 + (seconds * 1000.0).round() as EpochMs
    }

    fn start(phase: Phase, planned_seconds: i64, at: EpochMs) -> TimerEvent {
        TimerEvent::Start {
            at,
            id: RUN_ID.into(),
            phase,
            project_id: (phase == Phase::Focus).then(|| PROJECT_ID.into()),
            planned_seconds,
        }
    }

    fn focus() -> TimerEvent {
        start(Phase::Focus, 1500, T0)
    }

    fn play_from(from: TimerState, events: Vec<TimerEvent>) -> (TimerState, Vec<FocusSessionInput>) {
        let mut state = from;
        let mut sessions = vec![];
        for event in events {
            let result = reduce(&state, event);
            state = result.state;
            sessions.extend(result.session);
        }
        (state, sessions)
    }

    fn play(events: Vec<TimerEvent>) -> (TimerState, Vec<FocusSessionInput>) {
        play_from(TimerState::initial(T0), events)
    }

    fn session(status: SessionStatus, focused: i64, ended_at: EpochMs) -> FocusSessionInput {
        FocusSessionInput {
            id: RUN_ID.into(),
            project_id: PROJECT_ID.into(),
            started_at: T0,
            ended_at,
            planned_seconds: 1500,
            focused_seconds: focused,
            status,
            description: None,
        }
    }

    #[test]
    fn idle_start_runs_without_session() {
        let result = reduce(&TimerState::initial(T0), focus());
        assert_eq!(result.session, None);
        assert_eq!(
            serde_json::to_value(&result.state).unwrap(),
            json!({
                "status": "running",
                "run": {
                    "id": RUN_ID, "phase": "focus", "projectId": PROJECT_ID, "startedAt": T0,
                    "plannedSeconds": 1500, "accumulatedSeconds": 0.0, "description": null,
                    "completedFocusCount": 0
                },
                "resumedAt": T0,
                "updatedAt": T0
            })
        );
    }

    #[test]
    fn running_pause_accumulates_elapsed() {
        let (state, sessions) = play(vec![focus(), TimerEvent::Pause { at: s(100.0) }]);
        assert!(sessions.is_empty());
        let TimerState::Paused { run, updated_at } = state else { panic!("{state:?}") };
        assert_eq!(run.accumulated_seconds, 100.0);
        assert_eq!(updated_at, s(100.0));
    }

    #[test]
    fn paused_resume_runs_from_resume_instant() {
        let (state, sessions) = play(vec![
            focus(),
            TimerEvent::Pause { at: s(100.0) },
            TimerEvent::Resume { at: s(400.0) },
        ]);
        assert!(sessions.is_empty());
        assert!(matches!(state, TimerState::Running { resumed_at, updated_at, .. }
            if resumed_at == s(400.0) && updated_at == s(400.0)));
    }

    #[test]
    fn tick_before_end_is_noop() {
        let (running, _) = play(vec![focus()]);
        let result = reduce(&running, TimerEvent::Tick { at: s(1499.0) });
        assert_eq!(result, TimerResult { state: running, session: None });
    }

    #[test]
    fn tick_at_end_finishes_with_completed_session() {
        let (state, sessions) = play(vec![
            focus(),
            TimerEvent::Pause { at: s(100.0) },
            TimerEvent::Resume { at: s(400.0) },
            TimerEvent::Tick { at: s(5000.0) },
        ]);
        let ended_at = s(400.0 + 1400.0);
        assert!(matches!(state, TimerState::Finished { ended_at: e, updated_at, .. }
            if e == ended_at && updated_at == s(5000.0)));
        assert_eq!(sessions, vec![session(SessionStatus::Completed, 1500, ended_at)]);
    }

    #[test]
    fn finished_break_has_no_session() {
        let (state, sessions) = play(vec![
            start(Phase::ShortBreak, 300, T0),
            TimerEvent::Tick { at: s(300.0) },
        ]);
        assert!(matches!(state, TimerState::Finished { .. }));
        assert!(sessions.is_empty());
    }

    #[test]
    fn running_stop_abandons_with_floored_focused_time() {
        let (state, sessions) = play(vec![focus(), TimerEvent::Stop { at: s(90.7) }]);
        assert_eq!(
            state,
            TimerState::Idle {
                completed_focus_count: 0,
                last_phase: Some(Phase::Focus),
                updated_at: s(90.7)
            }
        );
        assert_eq!(sessions, vec![session(SessionStatus::Abandoned, 90, s(90.7))]);
    }

    #[test]
    fn paused_stop_does_not_count_paused_time() {
        let (state, sessions) = play(vec![
            focus(),
            TimerEvent::Pause { at: s(120.0) },
            TimerEvent::Stop { at: s(900.0) },
        ]);
        assert!(matches!(state, TimerState::Idle { .. }));
        assert_eq!(sessions, vec![session(SessionStatus::Abandoned, 120, s(900.0))]);
    }

    #[test]
    fn abandon_under_60_seconds_records_nothing() {
        assert!(play(vec![focus(), TimerEvent::Stop { at: s(59.9) }]).1.is_empty());
        assert_eq!(play(vec![focus(), TimerEvent::Stop { at: s(60.0) }]).1.len(), 1);
    }

    #[test]
    fn stopping_a_break_records_nothing() {
        let (state, sessions) = play(vec![
            start(Phase::LongBreak, 900, T0),
            TimerEvent::Stop { at: s(600.0) },
        ]);
        assert!(matches!(state, TimerState::Idle { completed_focus_count: 0, .. }));
        assert!(sessions.is_empty());
    }

    #[test]
    fn finished_acknowledge_counts_completed_focus() {
        let (state, sessions) = play(vec![
            focus(),
            TimerEvent::Tick { at: s(1500.0) },
            TimerEvent::Acknowledge { at: s(1600.0) },
        ]);
        assert_eq!(sessions.len(), 1);
        assert_eq!(
            state,
            TimerState::Idle {
                completed_focus_count: 1,
                last_phase: Some(Phase::Focus),
                updated_at: s(1600.0)
            }
        );
    }

    #[test]
    fn describe_sets_note_on_running_and_paused() {
        let (running, _) = play(vec![
            focus(),
            TimerEvent::Describe { at: s(10.0), text: Some("draft intro".into()) },
        ]);
        assert_eq!(running.run().unwrap().description.as_deref(), Some("draft intro"));
        assert_eq!(running.updated_at(), s(10.0));
        let (paused, _) = play_from(
            running,
            vec![
                TimerEvent::Pause { at: s(20.0) },
                TimerEvent::Describe { at: s(30.0), text: None },
            ],
        );
        assert!(matches!(paused, TimerState::Paused { .. }));
        assert_eq!(paused.run().unwrap().description, None);
        assert_eq!(paused.updated_at(), s(30.0));
    }

    #[test]
    fn describe_on_finished_focus_re_emits_session() {
        let (finished, sessions) = play(vec![focus(), TimerEvent::Tick { at: s(1500.0) }]);
        let described = reduce(
            &finished,
            TimerEvent::Describe { at: s(1510.0), text: Some("wrote tests".into()) },
        );
        assert_eq!(
            described.session,
            Some(FocusSessionInput {
                description: Some("wrote tests".into()),
                ..sessions[0].clone()
            })
        );
        assert!(matches!(described.state, TimerState::Finished { updated_at, .. } if updated_at == s(1510.0)));
    }

    #[test]
    fn unlisted_transitions_are_noops() {
        let paused = || vec![focus(), TimerEvent::Pause { at: s(1.0) }];
        let finished = || vec![focus(), TimerEvent::Tick { at: s(1500.0) }];
        let cases: Vec<(&str, Vec<TimerEvent>, TimerEvent)> = vec![
            ("idle + pause", vec![], TimerEvent::Pause { at: s(1.0) }),
            ("idle + resume", vec![], TimerEvent::Resume { at: s(1.0) }),
            ("idle + tick", vec![], TimerEvent::Tick { at: s(1.0) }),
            ("idle + stop", vec![], TimerEvent::Stop { at: s(1.0) }),
            ("idle + acknowledge", vec![], TimerEvent::Acknowledge { at: s(1.0) }),
            ("idle + describe", vec![], TimerEvent::Describe { at: s(1.0), text: Some("x".into()) }),
            ("running + start", vec![focus()], start(Phase::Focus, 60, s(1.0))),
            ("running + resume", vec![focus()], TimerEvent::Resume { at: s(1.0) }),
            ("running + acknowledge", vec![focus()], TimerEvent::Acknowledge { at: s(1.0) }),
            ("paused + pause", paused(), TimerEvent::Pause { at: s(2.0) }),
            ("paused + tick", paused(), TimerEvent::Tick { at: s(9999.0) }),
            ("paused + start", paused(), start(Phase::Focus, 60, s(2.0))),
            ("finished + tick", finished(), TimerEvent::Tick { at: s(1600.0) }),
            ("finished + stop", finished(), TimerEvent::Stop { at: s(1600.0) }),
            ("finished + start", finished(), start(Phase::Focus, 60, s(1600.0))),
        ];
        for (name, setup, event) in cases {
            let (before, _) = play(setup);
            let result = reduce(&before, event);
            assert_eq!(result, TimerResult { state: before, session: None }, "{name}");
        }
    }

    #[test]
    fn rejects_focus_without_project_or_duration() {
        let idle = TimerState::initial(T0);
        let no_project = TimerEvent::Start {
            at: T0,
            id: RUN_ID.into(),
            phase: Phase::Focus,
            project_id: None,
            planned_seconds: 1500,
        };
        assert_eq!(reduce(&idle, no_project).state, idle);
        assert_eq!(reduce(&idle, start(Phase::ShortBreak, 0, T0)).state, idle);
    }

    #[test]
    fn elapsed_excludes_paused_time_across_pauses() {
        let (state, _) = play(vec![
            focus(),
            TimerEvent::Pause { at: s(100.0) },
            TimerEvent::Resume { at: s(200.0) },
            TimerEvent::Pause { at: s(250.5) },
            TimerEvent::Resume { at: s(1000.0) },
        ]);
        assert_eq!(elapsed_seconds(&state, s(1010.0)), 160.5);
        assert_eq!(remaining_seconds(&state, s(1010.0)), 1339.5);
    }

    #[test]
    fn remaining_is_derived_from_the_clock_after_restore() {
        let (running, _) = play(vec![focus()]);
        let restored: TimerState =
            serde_json::from_str(&serde_json::to_string(&running).unwrap()).unwrap();
        assert_eq!(remaining_seconds(&restored, s(600.0)), 900.0);
    }

    #[test]
    fn elapsed_never_exceeds_planned_and_idle_is_zero() {
        let (state, _) = play(vec![focus()]);
        assert_eq!(elapsed_seconds(&state, s(99999.0)), 1500.0);
        assert_eq!(remaining_seconds(&state, s(99999.0)), 0.0);
        assert_eq!(elapsed_seconds(&TimerState::initial(T0), s(10.0)), 0.0);
    }

    fn complete_run(state: TimerState, phase: Phase, at: EpochMs) -> TimerState {
        play_from(
            state,
            vec![
                start(phase, 60, at),
                TimerEvent::Tick { at: at + 60_000 },
                TimerEvent::Acknowledge { at: at + 61_000 },
            ],
        )
        .0
    }

    #[test]
    fn long_break_after_every_fourth_focus() {
        let settings = TimerSettings::default();
        let mut state = TimerState::initial(T0);
        let mut suggested = vec![];
        for i in 0..10 {
            let phase = next_phase(&state, &settings);
            suggested.push(phase);
            state = complete_run(state, phase, s(i as f64 * 100.0));
        }
        use Phase::*;
        assert_eq!(
            suggested,
            [Focus, ShortBreak, Focus, ShortBreak, Focus, ShortBreak, Focus, LongBreak, Focus, ShortBreak]
        );
    }

    #[test]
    fn abandoned_focus_does_not_count_toward_long_break() {
        let settings = TimerSettings::default();
        let mut state = TimerState::initial(T0);
        for i in 0..3 {
            state = complete_run(state, Phase::Focus, s(i as f64 * 1000.0));
            state = complete_run(state, Phase::ShortBreak, s(i as f64 * 1000.0 + 500.0));
        }
        let (state, _) = play_from(
            state,
            vec![start(Phase::Focus, 1500, s(9000.0)), TimerEvent::Stop { at: s(9100.0) }],
        );
        assert_eq!(next_phase(&state, &settings), Phase::ShortBreak);
    }

    #[test]
    fn suggests_focus_after_a_skipped_break() {
        let (state, _) = play(vec![
            start(Phase::ShortBreak, 300, T0),
            TimerEvent::Stop { at: s(10.0) },
        ]);
        assert_eq!(next_phase(&state, &TimerSettings::default()), Phase::Focus);
    }

    #[test]
    fn idle_wire_shape_matches_contract() {
        assert_eq!(
            serde_json::to_value(TimerState::initial(T0)).unwrap(),
            json!({ "status": "idle", "completedFocusCount": 0, "lastPhase": null, "updatedAt": T0 })
        );
        let finished: TimerState = serde_json::from_value(json!({
            "status": "finished", "endedAt": T0, "updatedAt": T0,
            "run": { "id": RUN_ID, "phase": "long_break", "projectId": null, "startedAt": T0,
                     "plannedSeconds": 900, "accumulatedSeconds": 12.5, "description": null,
                     "completedFocusCount": 4 }
        }))
        .unwrap();
        assert_eq!(finished.run().unwrap().phase, Phase::LongBreak);
    }
}
