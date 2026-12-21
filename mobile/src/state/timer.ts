import { reduce, remainingSeconds, type FocusSessionInput, type TimerEvent, type TimerState } from "@pomodoru/shared";
import { AppState, Vibration } from "react-native";
import TimerService from "timer-service";
import { addToOutbox } from "@/lib/outbox";
import { phaseLabel } from "@/lib/phase";
import { outboxStore, timerStore } from "./stores";

/** Resolves a run's project id to the name shown in the notification. */
export type ProjectName = (projectId: string | null) => string | null;

export type Transition = { state: TimerState; session?: FocusSessionInput };

/**
 * Applies one reducer event: local storage first, then the outbox, then the native service.
 * Returns null for a no-op so callers only push real transitions to the server.
 */
export function applyTimerEvent(event: TimerEvent, projectName: ProjectName): Transition | null {
  const prev = timerStore.get();
  const result = reduce(prev, event);
  if (result.state === prev) return null;
  timerStore.set(result.state);
  const session = result.session;
  if (session) outboxStore.set((outbox) => addToOutbox(outbox, session));
  if (prev.status === "running" && result.state.status === "finished") {
    // The service's alarm notification rings at endsAt; leave it running so it isn't cancelled
    // by a foreground tick that lands a few milliseconds earlier.
    if (AppState.currentState === "active") Vibration.vibrate([0, 400, 200, 400]);
  } else {
    syncNativeService(result.state, projectName);
  }
  return result;
}

/** Adopts a state from another device when it is newer (last writer wins, as on the server). */
export function adoptTimerState(remote: TimerState, projectName: ProjectName): boolean {
  if (remote.updatedAt <= timerStore.get().updatedAt) return false;
  timerStore.set(remote);
  syncNativeService(remote, projectName);
  return true;
}

/** Idempotent: makes the foreground service match `state`. */
export function syncNativeService(state: TimerState, projectName: ProjectName): void {
  if (state.status !== "running") {
    TimerService.stop();
    return;
  }
  const { run } = state;
  const isFocus = run.phase === "focus";
  TimerService.start({
    endsAt: Math.round(Date.now() + remainingSeconds(state, Date.now()) * 1000),
    title: phaseLabel[run.phase],
    body: (isFocus ? projectName(run.projectId) : null) ?? "Pomodoru",
    doneTitle: isFocus ? "Focus done" : "Break over",
    doneBody: isFocus ? "Take a break when you're ready." : "Ready for the next focus?",
  });
}
