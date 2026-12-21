import type { FocusSessionInput, Phase, Run, TimerSettings, TimerState } from "./schemas";

export type TimerEvent =
  | {
      type: "start";
      at: number;
      id: string;
      phase: Phase;
      projectId: string | null;
      plannedSeconds: number;
    }
  | { type: "pause"; at: number }
  | { type: "resume"; at: number }
  | { type: "tick"; at: number }
  | { type: "stop"; at: number }
  | { type: "acknowledge"; at: number }
  | { type: "describe"; at: number; text: string | null };

export type TimerResult = { state: TimerState; session?: FocusSessionInput };

type Idle = Extract<TimerState, { status: "idle" }>;

/** An abandoned focus run shorter than this is discarded rather than recorded. */
export const MIN_ABANDONED_SECONDS = 60;

export function initialTimerState(now: number): TimerState {
  return { status: "idle", completedFocusCount: 0, lastPhase: null, updatedAt: now };
}

export function elapsedSeconds(state: TimerState, now: number): number {
  switch (state.status) {
    case "idle":
      return 0;
    case "running":
      return Math.min(
        state.run.plannedSeconds,
        state.run.accumulatedSeconds + Math.max(0, now - state.resumedAt) / 1000,
      );
    case "paused":
      return Math.min(state.run.plannedSeconds, state.run.accumulatedSeconds);
    case "finished":
      return state.run.plannedSeconds;
  }
}

export function remainingSeconds(state: TimerState, now: number): number {
  if (state.status === "idle") return 0;
  return state.run.plannedSeconds - elapsedSeconds(state, now);
}

export function nextPhase(state: Idle, settings: TimerSettings): Phase {
  if (state.lastPhase !== "focus") return "focus";
  const count = state.completedFocusCount;
  return count > 0 && count % settings.longBreakEvery === 0 ? "long_break" : "short_break";
}

export function reduce(state: TimerState, event: TimerEvent): TimerResult {
  const unchanged = { state };
  switch (state.status) {
    case "idle":
      switch (event.type) {
        case "start":
          return start(state, event);
        default:
          return unchanged;
      }

    case "running":
      switch (event.type) {
        case "pause":
          return {
            state: {
              status: "paused",
              run: { ...state.run, accumulatedSeconds: elapsedSeconds(state, event.at) },
              updatedAt: event.at,
            },
          };
        case "tick":
          return remainingSeconds(state, event.at) > 0 ? unchanged : finish(state, event.at);
        case "stop":
          return stop(state.run, elapsedSeconds(state, event.at), event.at);
        case "describe":
          return { state: { ...state, run: { ...state.run, description: event.text }, updatedAt: event.at } };
        default:
          return unchanged;
      }

    case "paused":
      switch (event.type) {
        case "resume":
          return { state: { status: "running", run: state.run, resumedAt: event.at, updatedAt: event.at } };
        case "stop":
          return stop(state.run, elapsedSeconds(state, event.at), event.at);
        case "describe":
          return { state: { ...state, run: { ...state.run, description: event.text }, updatedAt: event.at } };
        default:
          return unchanged;
      }

    case "finished":
      switch (event.type) {
        case "acknowledge":
          return { state: idleAfter(state.run, true, event.at) };
        case "describe": {
          // The session already left with the tick; re-emitting it under the same id lets sync overwrite it.
          const run = { ...state.run, description: event.text };
          return {
            state: { ...state, run, updatedAt: event.at },
            session: sessionOf(run, "completed", run.plannedSeconds, state.endedAt),
          };
        }
        default:
          return unchanged;
      }
  }
}

function start(state: Idle, event: Extract<TimerEvent, { type: "start" }>): TimerResult {
  const isFocus = event.phase === "focus";
  if (event.plannedSeconds <= 0 || (isFocus && event.projectId === null)) return { state };
  return {
    state: {
      status: "running",
      run: {
        id: event.id,
        phase: event.phase,
        projectId: isFocus ? event.projectId : null,
        startedAt: event.at,
        plannedSeconds: event.plannedSeconds,
        accumulatedSeconds: 0,
        description: null,
        completedFocusCount: state.completedFocusCount,
      },
      resumedAt: event.at,
      updatedAt: event.at,
    },
  };
}

function finish(state: Extract<TimerState, { status: "running" }>, at: number): TimerResult {
  const { run } = state;
  const endedAt = Math.round(state.resumedAt + (run.plannedSeconds - run.accumulatedSeconds) * 1000);
  return {
    state: { status: "finished", run, endedAt, updatedAt: at },
    session:
      run.phase === "focus" ? sessionOf(run, "completed", run.plannedSeconds, endedAt) : undefined,
  };
}

function stop(run: Run, elapsed: number, at: number): TimerResult {
  const focusedSeconds = Math.floor(elapsed);
  const keep = run.phase === "focus" && focusedSeconds >= MIN_ABANDONED_SECONDS;
  return {
    state: idleAfter(run, false, at),
    session: keep ? sessionOf(run, "abandoned", focusedSeconds, at) : undefined,
  };
}

function idleAfter(run: Run, finished: boolean, at: number): Idle {
  const completedFocusCount =
    run.phase === "long_break"
      ? 0
      : run.completedFocusCount + (finished && run.phase === "focus" ? 1 : 0);
  return { status: "idle", completedFocusCount, lastPhase: run.phase, updatedAt: at };
}

function sessionOf(
  run: Run,
  status: FocusSessionInput["status"],
  focusedSeconds: number,
  endedAt: number,
): FocusSessionInput {
  return {
    id: run.id,
    projectId: run.projectId!,
    startedAt: run.startedAt,
    endedAt,
    plannedSeconds: run.plannedSeconds,
    focusedSeconds,
    status,
    description: run.description,
  };
}
