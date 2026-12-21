import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import type { User } from "@pomodoru/shared";
import { getMe, updateMe } from "@/services/meService";
import { useStore } from "@/state/persisted";
import { Durations, settingsStore } from "@/state/stores";
import { useAuth } from "./useAuth";
import { queryKeys } from "./queryKeys";

const deviceTimeZone = () => Intl.DateTimeFormat().resolvedOptions().timeZone;

function adoptServerDurations(me: User) {
  if (!settingsStore.get().pending) settingsStore.set({ durations: Durations.parse(me), pending: false });
}

export function useMe() {
  const { signedIn } = useAuth();
  return useQuery({
    queryKey: queryKeys.me,
    enabled: signedIn,
    queryFn: async () => {
      let me = await getMe();
      const timeZone = deviceTimeZone();
      if (timeZone && me.timeZone !== timeZone) me = await updateMe({ timeZone });
      adoptServerDurations(me);
      return me;
    },
  });
}

/** Durations the timer uses. Local first, so they work offline; `PATCH /api/me` follows. */
export function useTimerSettings() {
  return useStore(settingsStore);
}

const sameDurations = (a: Durations, b: Durations) =>
  (Object.keys(a) as (keyof Durations)[]).every((key) => a[key] === b[key]);

let pushTimer: ReturnType<typeof setTimeout> | undefined;

export function useUpdateSettings() {
  const queryClient = useQueryClient();
  const { signedIn } = useAuth();
  const push = useMutation({
    mutationKey: ["update-settings"],
    mutationFn: () => updateMe(settingsStore.get().durations),
    onSuccess: (me) => {
      queryClient.setQueryData(queryKeys.me, me);
      settingsStore.set((local) => ({ ...local, pending: !sameDurations(local.durations, Durations.parse(me)) }));
    },
  });
  const update = (patch: Partial<Durations>) => {
    settingsStore.set((local) => ({ durations: { ...local.durations, ...patch }, pending: true }));
    // Stepping a duration taps many times; send one PATCH once the taps settle.
    clearTimeout(pushTimer);
    if (signedIn) pushTimer = setTimeout(() => push.mutate(), 800);
  };
  return {
    update,
    /** Moves one duration by `delta`, ignoring steps outside the contract's limits. */
    step(key: keyof Durations, delta: number) {
      const next = Durations.shape[key].safeParse(settingsStore.get().durations[key] + delta);
      if (next.success) update({ [key]: next.data });
    },
    /** Retries a change made offline. */
    flush() {
      if (signedIn && settingsStore.get().pending && !push.isPending) push.mutate();
    },
  };
}
