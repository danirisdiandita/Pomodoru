# Pomodoru desktop design

The Linux app adapts the root `DESIGN.md` to GPUI. The look stays the same: a warm cream canvas, white cards floating on it, and one orange used only for actions, active states and the heatmap. Light theme only. The tokens below live in `src/theme.rs` as Rust constants and functions. Change them there, not in views.

## Colors

| Token (`theme.rs`) | Value | Use |
|---|---|---|
| `flame()` | `#fa5d00` | Primary buttons, active nav marker, eyebrows, selected weekdays, heatmap level 4 |
| `flame_hover()` | `#e15400` | Primary button hover (about 10% darker) |
| `marigold()` | `#fee3b5` | Unsynced-sessions banner background |
| `parchment()` | `#e3d6c5` | Sidebar divider, empty cycle dots |
| `ink()` | `#1d1e1c` | Text, selected pills, tooltip background |
| `paper()` | `#ffffff` | Cards, inputs, secondary buttons |
| `cream()` | `#fff8f1` | Window background. Never use white for the canvas. |
| `mist()` | `#d9d9d9` | Pill borders, future heatmap days |
| `stone()` | `#615f5c` | Secondary text |
| `driftwood()` | `#8e8b87` | Placeholders, metadata |
| `bone()` | `#c0bbb6` | Input and secondary button borders |
| `smoke()` | `#a5a19c` | Countdown while paused |
| `heat(level)` | `#f3ebe2`, `#fee3b5`, `#fdb877`, `#fb8a3c`, `#fa5d00` | Heatmap levels 0 to 4, from `docs/architecture.md` |

## Type

Fonts are embedded from `assets/fonts/` and registered at startup. `scripts/fonts.sh` rebuilds them as static instances of the Google Fonts variable files (both OFL, licenses next to the files).

- `FONT_UI` is Inter (400, 500, 600, 700). Everything functional.
- `FONT_DISPLAY` is Fraunces (400, 600, opsz 72, soft). Page titles, the countdown, stat values and the wordmark only.

| Token | Size | Use |
|---|---|---|
| `TEXT_CAPTION` | 13 | Labels, pills, eyebrows (uppercase, semibold, orange) |
| `TEXT_BODY` | 15 | Body, buttons, nav |
| `TEXT_SUBHEADING` | 18 | Stepper values, project names |
| `TEXT_HEADING` | 24 | Card titles, wordmark |
| `TEXT_HEADING_LG` | 28 | Stat tile values (Fraunces) |
| `TEXT_DISPLAY` | 48 | Page titles (Fraunces) |
| `TEXT_COUNTDOWN` | 112 | Main countdown (Fraunces) |
| `TEXT_COUNTDOWN_MINI` | 40 | Mini timer countdown (Fraunces) |

## Shape and depth

- `RADIUS_BUTTON` 16 px for buttons and inputs, `RADIUS_CARD` 20 px for cards, `RADIUS_PILL` for pills, round buttons and dots.
- `shadow_sm()` `rgba(0,0,0,.2) 0 1px 4px` on primary buttons and the active nav item.
- `shadow_card()` `rgba(250,166,0,.25) 6px 4px 24px` on cards: depth comes from a warm glow, not from borders.

## Windows

| Window | Size | Notes |
|---|---|---|
| Main | 1200 x 800, min 980 x 640 | Sidebar (`SIDEBAR_WIDTH` 216) plus a scrolling content column, 40 px side padding |
| Mini timer | 248 x 124, fixed | Countdown, project or phase, play/pause and "open main window". Kept above other windows (see below). |

The app also adds a tray item (`src/tray/`): a tomato icon with the countdown next to it while a run is active (`❚❚` prefix when paused, "Done" when finished). Its menu starts, pauses, resumes and stops the timer, opens the main window or mini timer, and quits. On macOS it sits in the menu bar as a template icon (`mac.rs`). On Linux it is a StatusNotifierItem with the countdown as its Ayatana label (`linux.rs`), drawn white for a dark top bar. GNOME shows it only with an AppIndicator extension, which Ubuntu enables by default. With no tray host the item is skipped.

While the tray item shows, closing the main window keeps the app running in it; on macOS the Dock icon goes too. Open Pomodoru, the mini timer's ↗ button or launching the app again brings the window back. On Linux a later launch finds the running app through `instance.sock` in the data directory, asks it to show its window and exits (`src/instance.rs`). Quit Pomodoru (or ⌘Q) quits. Without a tray item, closing the main window quits.

The app runs through XWayland when `DISPLAY` is set, because GNOME's Wayland compositor gives clients no way to stay on top, while it honours `_NET_WM_STATE_ABOVE` for X11 windows. `POMODORU_WAYLAND=1` runs natively on Wayland, where the mini timer uses wlr-layer-shell if the compositor has it and is a normal window otherwise.

## Components (`src/ui/widgets.rs`)

- `primary_button`: orange fill, white semibold text, 12 x 24 padding. One per view where possible.
- `secondary_button`: white fill, bone border, orange border and text on hover.
- `text_link`: orange medium text, underline on hover (Archive).
- `pill`: filters and pickers. Selected is ink on white text, unselected is white with a mist border.
- `card`: white, 20 px radius, warm glow, 32 px padding.
- `eyebrow` + `page_title`: every screen opens with a small orange uppercase label over a Fraunces title.
- `stepper`: `- value +` with round buttons, used for minutes, target and cadence instead of number fields.
- `TextInput` (`src/ui/text_input.rs`): single-line input adapted from gpui's input example, orange border when focused.
- Heatmap (`src/ui/stats.rs`): 12 px cells, 3 px gaps, Sunday-first weeks, month labels over the first full week, today outlined in ink, future days outlined in mist, dark tooltip "Xh Ym on YYYY-MM-DD".

## Screens

- **Timer**: project pills, phase pills with the suggested phase marked, big countdown, cycle dots (one per focus until the long break), Start / Pause / Resume / Stop, and for a finished run "Start <next phase>" plus "Not now". A session note field appears for focus runs.
- **Stats**: project filter (All projects first), four stat tiles, the year heatmap with a legend.
- **Projects**: list on the left, editor card on the right (name, description, daily target, weekday toggles, Save, Cancel, Archive).
- **Settings**: timer lengths, account (sign in / out), sync status with the unsynced count and Sync, server URL, data folder and display backend.

The marigold banner "You have N unsynced sessions" with **Sync** sits under the page title on every screen while the outbox is not empty.

## Copy

Product name is Pomodoru. No Harvest names, copy or logos. Short, plain sentences: "Focus done", "Break over", "Ready for a short break?".
