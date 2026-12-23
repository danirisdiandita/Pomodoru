import { FocusSessionInput, initialTimerState, TimerState, User } from "@pomodoru/shared";
import * as SecureStore from "expo-secure-store";
import type { Outbox } from "@/lib/outbox";
import { memoryStore, persistedStore, type Store } from "./persisted";

export const timerStore = persistedStore("timer", (raw) => TimerState.safeParse(raw).data ?? null, () =>
  initialTimerState(Date.now()),
);

export const outboxStore = persistedStore<Outbox>(
  "outbox",
  (raw) => {
    if (typeof raw !== "object" || raw === null) return null;
    const entries = Object.values(raw).flatMap((item) => FocusSessionInput.safeParse(item).data ?? []);
    return Object.fromEntries(entries.map((session) => [session.id, session]));
  },
  () => ({}),
);

/** Sessions the server will never accept (invalid, or a project that isn't the user's). Kept so nothing is silently lost. */
export const rejectedStore = persistedStore<FocusSessionInput[]>(
  "rejected-sessions",
  (raw) => (Array.isArray(raw) ? raw.filter((item): item is FocusSessionInput => typeof item === "object" && item !== null) : null),
  () => [],
);

export const Durations = User.pick({
  focusMinutes: true,
  shortBreakMinutes: true,
  longBreakMinutes: true,
  longBreakEvery: true,
});
export type Durations = ReturnType<typeof Durations.parse>;

export const DEFAULT_DURATIONS: Durations = {
  focusMinutes: 25,
  shortBreakMinutes: 5,
  longBreakMinutes: 15,
  longBreakEvery: 4,
};

/** `pending` means the local values have not reached `PATCH /api/me` yet, so the server copy must not overwrite them. */
export type LocalSettings = { durations: Durations; pending: boolean };

export const settingsStore = persistedStore<LocalSettings>(
  "settings",
  (raw) => {
    const durations = Durations.safeParse((raw as LocalSettings | null)?.durations).data;
    return durations ? { durations, pending: (raw as LocalSettings).pending === true } : null;
  },
  () => ({ durations: DEFAULT_DURATIONS, pending: false }),
);

export type Preferences = { apiBaseUrl: string | null; projectId: string | null };

export const preferencesStore = persistedStore<Preferences>(
  "preferences",
  (raw) => {
    if (typeof raw !== "object" || raw === null) return null;
    const { apiBaseUrl, projectId } = raw as Record<string, unknown>;
    return {
      apiBaseUrl: typeof apiBaseUrl === "string" ? apiBaseUrl : null,
      projectId: typeof projectId === "string" ? projectId : null,
    };
  },
  () => ({ apiBaseUrl: null, projectId: null }),
);

export const DEFAULT_API_URL = process.env.EXPO_PUBLIC_API_URL || "http://10.0.2.2:8787";

export function apiBaseUrl(): string {
  return (preferencesStore.get().apiBaseUrl ?? DEFAULT_API_URL).replace(/\/+$/, "");
}

const TOKEN_KEY = "pomodoru.token";

/** True when the server rejected the token, so the sign-in screen can say why it is showing. */
export const sessionExpiredStore = memoryStore(false);

/** The access token lives in the Android keystore via expo-secure-store, never in SQLite. */
export const tokenStore: Store<string | null> = (() => {
  let token = SecureStore.getItem(TOKEN_KEY);
  const listeners = new Set<() => void>();
  return {
    get: () => token,
    set(next) {
      const resolved = typeof next === "function" ? next(token) : next;
      if (resolved === token) return;
      token = resolved;
      if (resolved === null) void SecureStore.deleteItemAsync(TOKEN_KEY);
      else SecureStore.setItem(TOKEN_KEY, resolved);
      listeners.forEach((listener) => listener());
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
})();
