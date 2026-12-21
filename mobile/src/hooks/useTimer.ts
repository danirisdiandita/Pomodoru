import { nextPhase, reduce, type Phase, type TimerEvent, type TimerState } from "@pomodoru/shared";
import { useMutation, useQuery } from "@tanstack/react-query";
import { uuid } from "expo";
import { useEffect, useEffectEvent } from "react";
import { AppState } from "react-native";
import { ensureNotificationPermission } from "@/lib/notificationPermission";
import { getTimer, putTimer } from "@/services/timerService";
import { useStore } from "@/state/persisted";
import { settingsStore, timerStore, type Durations } from "@/state/stores";
import { adoptTimerState, applyTimerEvent, syncNativeService } from "@/state/timer";
import { useAuth } from "./useAuth";
import { useProjectName } from "./useProjects";
import { queryKeys } from "./queryKeys";
import { useSyncSessions } from "./useSyncSessions";
import { useMe, useUpdateSettings } from "./useMe";

const plannedSeconds = (phase: Phase, durations: Durations) =>
  60 *
  (phase === "focus"
    ? durations.focusMinutes
    : phase === "short_break"
      ? durations.shortBreakMinutes
      : durations.longBreakMinutes);

/** The phase a tap on "start" begins: from idle the reducer's suggestion, from finished the one after it. */
export function suggestedPhase(state: TimerState, durations: Durations): Phase {
  const idle = state.status === "finished" ? reduce(state, { type: "acknowledge", at: state.updatedAt }).state : state;
  return idle.status === "idle" ? nextPhase(idle, durations) : "focus";
}

export function useTimer() {
  const state = useStore(timerStore);
  const { durations } = useStore(settingsStore);
  const { signedIn } = useAuth();
  const projectName = useProjectName();
  const { sync } = useSyncSessions();
  const push = useMutation({
    mutationKey: ["put-timer"],
    mutationFn: putTimer,
    onSuccess: ({ state: stored }) => {
      if (stored) adoptTimerState(stored, projectName);
    },
  });

  const dispatch = (event: TimerEvent) => {
    const transition = applyTimerEvent(event, projectName);
    if (!transition) return;
    if (signedIn) push.mutate(transition.state);
    if (transition.session) sync();
  };

  const start = (phase: Phase, projectId: string | null) => {
    void ensureNotificationPermission();
    const at = Date.now();
    if (timerStore.get().status === "finished") dispatch({ type: "acknowledge", at });
    dispatch({ type: "start", at, id: uuid.v4(), phase, projectId, plannedSeconds: plannedSeconds(phase, durations) });
  };

  return {
    state,
    suggestedPhase: suggestedPhase(state, durations),
    start,
    pause: () => dispatch({ type: "pause", at: Date.now() }),
    resume: () => dispatch({ type: "resume", at: Date.now() }),
    // A run that overran while backgrounded must finish, not be abandoned.
    stop: () => {
      const at = Date.now();
      dispatch({ type: "tick", at });
      dispatch({ type: "stop", at });
    },
    tick: () => dispatch({ type: "tick", at: Date.now() }),
    acknowledge: () => dispatch({ type: "acknowledge", at: Date.now() }),
    describe: (text: string) => dispatch({ type: "describe", at: Date.now(), text: text.trim() || null }),
  };
}

/**
 * Mounted once while signed in or in demo mode: on every return to the foreground it finishes an
 * overrun run, restores the native service, pulls the server timer and user, and retries pending uploads.
 */
export function useTimerLifecycle() {
  const { signedIn } = useAuth();
  const projectName = useProjectName();
  const { tick } = useTimer();
  const { sync } = useSyncSessions();
  const settings = useUpdateSettings();
  // Loaded here so the time zone and server durations arrive without visiting Settings.
  useMe();
  const remote = useQuery({
    queryKey: queryKeys.timer,
    enabled: signedIn,
    staleTime: 0,
    queryFn: getTimer,
  });

  const onForeground = useEffectEvent(() => {
    tick();
    const state = timerStore.get();
    if (state.status !== "finished") syncNativeService(state, projectName);
    sync();
    settings.flush();
  });

  useEffect(() => {
    onForeground();
    const subscription = AppState.addEventListener("change", (status) => {
      if (status === "active") onForeground();
    });
    return () => subscription.remove();
  }, []);

  const adopt = useEffectEvent((state: TimerState) => adoptTimerState(state, projectName));
  useEffect(() => {
    if (remote.data?.state) adopt(remote.data.state);
  }, [remote.data]);
}
