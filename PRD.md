make pomodoro tracking consists of: 
1. backend: hono drizzle cloudflare d1 tech stack
2. mobile expo react native app 
3. desktop gpui rust
use pomodoro tracking but every progress is like github daily charts + target 
the project is like this: 

1. using moon repo to initialise moon run :dev that will run ./backend, ./mobile, and ./desktop 
2. make dedicated DESIGN.md to ./mobile and ./desktop based on ./DESIGN.md
3. for expo react native follow this pattern => use expo ui => every backend operation needs to have service file that connect to backend => custom hook useCustomHook (e.g) with tanstack query in place => and mention this custom hook 
4. for desktop app use gpui rust


study this as inspiration /home/dani/Documents/indiehacking/Deep-Work-Tracker but now it is more like desktop and mobile for pomodoro

for mobile app can you make some sort of background tracking timer? make sure do not overfetch, i still can minimise and use other app


for expo app: use npx expo run:android 


moon run :dev will run => npx expo run:android, backend, and desktop app

---

# Open questions (answer before any work starts)

Write your answer under each `Answer:` line. Leave it blank if you want me to pick, and I'll write down which default I chose.

## A. Product scope

1. **Accounts:** Do users sign in, so mobile and desktop share the same data? If yes, which method: email + password, Google, magic link, or something else? Deep-Work-Tracker used NextAuth with Google and credentials.
   Answer: something lightweight with google sign in, probably like /home/dani/Documents/indiehacking/TelePrompter/api (but this is golang), better auth probably okay but if only google sign in leh 

2. **Cross-device sync of a running timer:** If I start a pomodoro on desktop, should mobile show it running live? Or does each device run its own timers and only sync finished sessions? Live sync means polling or websockets (Durable Objects), which works against "don't overfetch".
   Answer: probably sync but more similar to useFocus in react 

3. **Offline:** Should the timer work with no network and sync later? Or is "online required to save a session" acceptable for v1?
   Answer: yes, no network and sync later but show "You have unsynced" => need a button to sync 

4. **Projects / tags:** Like Deep-Work-Tracker (projects with `target_minutes` + active `weekday`s), or a single global pomodoro count with no projects?
   Answer: follow deep work tracker 

5. **What is the "target"?** Daily, weekly, or both? Counted in pomodoros (e.g. 8/day) or in minutes? Per project or global? Should it apply only on chosen weekdays?
   Answer: choosen weekday 

6. **Heatmap meaning:** In the GitHub-style grid, does one cell's intensity mean pomodoros completed, focus minutes, or % of the daily target reached? One heatmap overall, or one per project too? How far back: last 365 days like GitHub, or something else?
   Answer: follow deep work tracker 

7. **Streaks:** Track current and longest streak (days the target was hit)?
   Answer: yes 

8. **Pomodoro rules:** Defaults of 25 min focus / 5 min short break / 15 min long break every 4 pomodoros, user-configurable? Should breaks be tracked/stored, or only focus sessions?
   Answer: follow pomodoros 

9. **Interrupted pomodoros:** If I stop at 18/25 min, does it count as a partial session (minutes count, pomodoro doesn't), get discarded, or get saved as "abandoned"?
   Answer: get saved 

10. **Pause:** Can a pomodoro be paused and resumed, or only started and stopped (classic pomodoro)?
    Answer: can be paused 

11. **Session notes:** Optional description per session, like Deep-Work-Tracker's `Session.description`?
    Answer: yes

12. **Out of scope for v1?** Confirm none of these are wanted now: payments/subscriptions (Paddle as in Deep-Work-Tracker), teams/sharing, public profile heatmap, analytics (PostHog), emails, iOS build, web app.
    Answer: no payment, everything open source, no team sharing, no public profile heatmap, no posthog, no emails, no iOS build, no web app 

## B. Backend (Hono + Drizzle + D1)

13. **Auth implementation:** Better Auth (has a Drizzle/D1 adapter), a hand-rolled JWT, or Cloudflare Access? Tokens stored in SecureStore on mobile and the OS keychain on desktop. OK?
    Answer: use cloudflare access!! tokens yes

14. **Timezones:** A day boundary for the heatmap comes from the user's timezone. Should it be stored on the user (as Deep-Work-Tracker did) or sent by each client? Should the heatmap be computed on the server (a single `GET /stats/heatmap?from&to`) or on the client from raw sessions? I recommend the server, so the response stays small.
    Answer: use server 

15. **Deploy:** Is v1 local only (`wrangler dev` with local D1), or also deploy to Cloudflare? If deploying, do you already have a Cloudflare account/D1 database, and a domain?
    Answer: local only right now 

16. **Shared types:** OK to add a `packages/shared` (zod schemas + types) used by backend and mobile? Desktop is Rust, so it would mirror these by hand or through generated OpenAPI.
    Answer: yes 

## C. Mobile (Expo)

17. **"Expo UI":** Do you mean `@expo/ui` (native Jetpack Compose / SwiftUI components, still beta)? Or a general "use Expo libraries" approach with your own styled components from DESIGN.md? `@expo/ui` uses native Material styling, which clashes with the Harvest-like design.
    Answer: hmmm, use Expo libraries 

18. **Platforms:** Android only (since `npx expo run:android`), or iOS too later?
    Answer: android only 

19. **Background timer approach:** My plan is to store `started_at` + `planned_end_at` and compute the remaining time from the clock. No ticking in the background, no polling. Schedule a local notification for the end time, and show an ongoing notification with a native countdown (Android chronometer) while running. Talk to the backend only on start, stop, or complete. Is that enough? Or do you want an Android foreground service, which is more reliable but needs a custom native module/config plugin and Play Store justification?
    Answer: android foreground service if you can, and i will deploy as apk to my phone, no Google Play currently 

20. **End of pomodoro:** Sound, vibration, notification? Auto-start the break, or wait for a tap?
    Answer: sound + vibration + wait for a tap 

21. **Navigation:** Expo Router with tabs (Timer / Stats / Projects / Settings)? Any screens you specifically want?
    Answer: that's it 

22. **Hooks pattern:** I read item 3 as: `services/sessionService.ts` (fetch calls) → `hooks/useSessions.ts` (TanStack Query wrapping the service) → screens only use hooks. Should this rule also be documented in `mobile/AGENTS.md`? That's what I took "mention this custom hook" to mean.
    Answer: yes 

23. **Android device:** Do you develop on an emulator or a physical device? The backend URL differs: `10.0.2.2` for the emulator, your LAN IP or `adb reverse` for a device.
    Answer: emulator + physical device later

## D. Desktop (GPUI)

24. **Target OS:** Linux only (your machine), or macOS/Windows too? GPUI's Windows support is the least mature.
    Answer: linux only right now 

25. **Desktop features:** Same as mobile (timer + heatmap + projects + settings)? Or a lighter tray/menubar timer with stats in a window? A system tray icon, global hotkey to start/stop, or always-on-top mini timer?
    Answer: same as mobile + always-on-top mini timer 

26. **GPUI source:** Use `gpui` from the Zed git repo (pinned commit), or the crates.io release? Is it OK to add `gpui-component` (longbridge) for ready-made widgets, or should everything be hand-built?
    Answer: zed repo 

## E. Monorepo / tooling

27. **Package manager / JS runtime:** bun, pnpm, or npm?
    Answer: anything that can be deployed to cloudflare worker + d1  

28. **`moon run :dev`:** `npx expo run:android` rebuilds the native app on every run, which is slow, and it needs an emulator/device up. Should `:dev` do that every time? Or should it run `expo start` (Metro only) after the first build, with a separate `moon run mobile:android` to build and install? Should moon start the emulator?
    Answer: moon run :dev will run npx expo:android and all of others, 

29. **Lint/format/tests:** Any preferences (Biome vs ESLint+Prettier, Vitest)? Is a minimal set of tests wanted for v1?
    Answer: any lint okay + no formatter + use vitest okay 

## F. Design

30. **Fonts:** MuotoWeb and Monarch are commercial fonts. Should I use the listed substitutes (Inter + a free serif such as Instrument Serif or Fraunces), or do you have licenses?
    Answer: Inter + fraunces 

31. **Dark mode:** DESIGN.md is light only. Should I add a dark variant for mobile/desktop, or stay light only?
    Answer: light only 

32. **Heatmap colors:** Should I use an orange ramp (cream → Marigold Glow → Harvest Flame) instead of GitHub green?
    Answer: yes 

33. **Name/branding:** Is the app called "Pomodoru"? DESIGN.md is a style reference taken from Harvest. Should I use only the visual language (colors, radii, spacing) and keep all Harvest names, copy and logos out of the app? That's my assumption.
    Answer: yes Pomodoru + remove harvest names copy and logo
