# mobile/AGENTS.md

Pomodoru for Android: Expo SDK 58, expo-router, TanStack Query, and a local Kotlin module for the background timer. `docs/architecture.md` at the repo root is the contract. Read it before changing behaviour.

Expo changes every SDK. Check the installed version in `package.json` and read the matching docs (`https://docs.expo.dev/versions/v58.0.0/`) before you use an Expo API. Add Expo packages with `npx expo install <pkg>` so the version matches the SDK.

## Data-access rule (mandatory)

Every backend call goes through three layers. Never skip one.

1. **Service**: `src/services/<thing>Service.ts`. Plain async functions over `apiFetch` (`src/services/apiClient.ts`). `apiFetch` adds the `cf-access-token` header, parses every response with a zod schema from `@pomodoru/shared`, and throws `ApiError` (`kind`: `network`, `http`, `invalid-response`; `status` for HTTP errors).
2. **Hook**: `src/hooks/use<Thing>.ts`. Wraps the service in TanStack Query (`useQuery`, `useInfiniteQuery`, `useMutation`). Query keys live in `src/hooks/queryKeys.ts`.
3. **Screen**: files under `src/app/`. Screens import hooks only, never `src/services/*` and never `src/state/*`.

Never add `refetchInterval` or any polling. Data refreshes when the app returns to the foreground: `focusManager` is wired to `AppState` and `onlineManager` to NetInfo in `src/lib/queryClient.ts`.

### Hooks

| Hook | Wraps | Notes |
|---|---|---|
| `useAuth` | token store | `{ signedIn }` |
| `useSignIn` | `authService.signInWithBrowser` | `openAuthSessionAsync(<api>/auth/login?redirect=pomodoru://auth)`, token to expo-secure-store |
| `useSignOut` | | Clears the token and query cache. Keeps the timer and outbox. |
| `useLoadDemoData` | | Dev only. Placeholder token plus fixtures, for running without a backend. |
| `useMe` | `meService.getMe` | Sends the device time zone with `PATCH /api/me` when it differs. Adopts server durations unless a local change is pending. |
| `useTimerSettings` | settings store | Durations the timer uses, available offline. |
| `useUpdateSettings` | `meService.updateMe` | Writes locally first, then `PATCH /api/me`. `flush()` retries a change made offline. |
| `useProjects` | `projectsService.listProjects` | Cached and persisted for offline use. |
| `useProjectName` | `useProjects` | id to name lookup. |
| `useUpsertProject` | `projectsService.upsertProject` | Online only. |
| `useArchiveProject` | `projectsService.archiveProject` | Online only. |
| `useStats` | `statsService.getStats` | Per year and project (`null` = all). |
| `useSessions` | `sessionsService.listSessions` | Infinite query, newest first. |
| `useSyncSessions` | `sessionsService.syncSessions` | `{ unsynced, sync, isSyncing, error }`. Drains the outbox in batches of 200. |
| `useTimer` | `timerService.putTimer` | Timer state and actions. Each transition runs the shared reducer, persists locally, then pushes best-effort. |
| `useTimerLifecycle` | `timerService.getTimer` | Mounted once in the tabs layout. On each foreground: `tick`, restore the native service, adopt a newer server timer, sync the outbox, flush settings. |
| `useNow` | | 1 s clock, only while a run is running and the app is in the foreground. |
| `useApiBaseUrl`, `useSelectedProjectId`, `useOnline` | preferences store, `onlineManager` | |

## Local state

`src/state/` holds what must work offline. It is persisted in `expo-sqlite/kv-store`, with synchronous reads so the first frame after a cold start is right.

- `timerStore`: the shared `TimerState`. `src/state/timer.ts` is the only writer. It runs `reduce` from `@pomodoru/shared`, then updates the outbox, then the native service. Never mutate timer fields anywhere else.
- `outboxStore`: unsynced `FocusSessionInput`s keyed by id. Merge rules and tests are in `src/lib/outbox.ts`.
- `settingsStore`: timer durations plus a `pending` flag.
- `preferencesStore`: API base URL override and the last selected project.
- `tokenStore`: the access token, in expo-secure-store.

## Background timer

`modules/timer-service` is a local Expo module (Kotlin). JS calls `TimerService.start({ endsAt, title, body, doneTitle, doneBody })` and `TimerService.stop()`, only from `src/state/timer.ts`. The service only displays and alarms. The reducer stays the source of truth, and remaining time is always derived from the clock.

- `TimerForegroundService` is a `specialUse` foreground service. Its ongoing notification shows a native countdown chronometer to `endsAt`.
- `endsAt` is scheduled with `AlarmManager.setExactAndAllowWhileIdle`. `TimerAlarmReceiver` posts the high-importance "Focus done" / "Break over" notification (sound and vibration), then stops the service. AlarmManager is used rather than a Handler because Handler delays stop while the CPU sleeps in Doze, and the alarm survives the process being killed.
- Pause, stop and acknowledge call `stop()`. Finishing a run leaves the service alone, so the alarm is not cancelled by a foreground tick that lands first.

## Commands

```bash
moon run mobile:dev         # npx expo run:android: build, install, start Metro
moon run mobile:typecheck
moon run mobile:lint        # oxlint
moon run mobile:test        # vitest, pure helpers in src/lib only
```

Under `moon run :dev`, Metro's keyboard shortcuts (`a`, `r`, `m`) don't work. moon pipes each task's output and every task shares one terminal, so keys never reach Expo. Use the emulator window instead: press `R` twice to reload, or `Ctrl+M` for the dev menu. Edits reload on their own through Fast Refresh. If you want Metro's keys, run the mobile app in its own terminal:

```bash
moon run backend:dev desktop:dev     # terminal 1
cd mobile && npx expo run:android    # terminal 2, Metro keys work here
```

Start the emulator with a window (Android Studio's Device Manager, or `emulator -avd <name>`), never with `-no-window`. With a headless emulator the app installs and runs, but you can't see it.

`android/` is generated by prebuild and ignored. Configure native behaviour in `app.json` or in `modules/timer-service`, never by editing `android/`.

## Backend URL

The default is `http://10.0.2.2:8787`, which is the host machine as seen from the Android emulator. Override it with `EXPO_PUBLIC_API_URL` at build time, or in Settings or on the sign-in screen at runtime. On a physical phone, either use the computer's LAN address (`http://192.168.x.y:8787`, with wrangler listening on `0.0.0.0`), or run `adb reverse tcp:8787 tcp:8787` and use `http://localhost:8787`. Cleartext HTTP is allowed for development through `expo-build-properties`.

## Offline demo

With no backend running, tap **Use offline demo data** on the sign-in screen (debug builds only). It sets a placeholder token and fills the query cache with fixtures. A real backend rejects the token with 401, which signs out.
