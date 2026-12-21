# Pomodoru mobile design

This file adapts the root `DESIGN.md` to a phone. The tokens live in `src/theme.ts`, and components use those tokens rather than literal values. The product name is Pomodoru. Never use the source brand's names, copy or logos.

## Principles

- The page is cream (`#fff8f1`), never white. White is for cards and inputs that float on it.
- Orange (`#fa5d00`) is the only accent. Use it for the primary button, the active tab, the progress fill, filled weekday dots and the top step of the heatmap ramp. Body text is never orange.
- Text is warm near-black (`#1d1e1c`), with warm grays for secondary text. Never use pure black.
- The theme is light only. `app.json` sets `userInterfaceStyle: "light"`.

## Colour tokens (`colors`)

| Token | Value | Use |
|---|---|---|
| `flame` | `#fa5d00` | Primary button, active tab, eyebrow labels, progress fill |
| `flamePressed` | `#e15400` | Pressed primary button, error text |
| `marigold` | `#fee3b5` | Unsynced banner background |
| `parchment` | `#e3d6c5` | Card shadow tint |
| `ink` | `#1d1e1c` | Text, selected chip fill |
| `paper` | `#ffffff` | Cards, inputs, tab bar |
| `cream` | `#fff8f1` | Screen background |
| `mist` | `#d9d9d9` | Tab bar top border |
| `stone`, `ironwood`, `driftwood` | `#615f5c`, `#4a4a47`, `#8e8b87` | Secondary, strong secondary and tertiary text |
| `bone` | `#c0bbb6` | Input, chip and secondary button borders |

Heatmap ramp (`heatmapRamp`, from `docs/architecture.md`): `#f3ebe2`, `#fee3b5`, `#fdb877`, `#fb8a3c`, `#fa5d00` for levels 0 to 4. No green anywhere.

## Type (`type`, `fonts`)

Inter replaces MuotoWeb and Fraunces replaces Monarch. Both load through `@expo-google-fonts`. Android ignores `fontWeight` on custom fonts, so each weight is its own family (`Inter_600SemiBold` and so on).

| Token | Font | Size / line | Use |
|---|---|---|---|
| `countdown` | Fraunces 400 | 84 / 96 | The timer digits, the one hero moment |
| `title` | Fraunces 400 | 34 / 40 | Screen titles |
| `heading` | Inter 600 | 24 / 30 | Stat values |
| `subheading` | Inter 600 | 18 / 25 | Card titles |
| `body` | Inter 400 | 16 / 22 | Body text and inputs |
| `label` | Inter 600 | 14 / 18 | Buttons, chips, field labels |
| `eyebrow` | Inter 600 | 13, uppercase | Orange label above a screen title |
| `caption` | Inter 500 | 13 / 18 | Hints, metadata |

Inter carries the root file's 0.015em tracking. The desktop scale (48 and 72 px display) shrinks on a phone. Fraunces appears only for screen titles and the countdown.

## Shape and space

- Radii: 16 for buttons, inputs and the stepper (`radius.control`), 20 for cards (`radius.card`), pill for chips and weekday dots.
- Spacing: 4, 8, 12, 16, 20, 24, 32 (`space.xs` to `space.xxxl`). Screens pad 20. Cards pad 20, and 16 for compact tiles.
- Elevation: cards use `elevation: 6` with a parchment shadow colour. The primary button uses `elevation: 2`. Android has no coloured blur, so the warm glow becomes a low, tinted elevation.

## Components

- **Screen**: cream background, safe area, an orange eyebrow over a Fraunces title, then a 16 gap stack.
- **Card**: white, radius 20, warm elevation.
- **Button**: `primary` is orange fill with white text. `secondary` is white with a bone border. `ghost` is orange text only. All are at least 48 tall with radius 16.
- **Chip**: a pill. Unselected is white with a bone border. Selected is ink fill with white text. Used for the phase, project and filter pickers.
- **Field**: label, white input with a bone border and radius 16, optional caption hint.
- **Unsynced banner**: marigold card reading "You have N unsynced sessions", with a secondary **Sync** button.
- **Heatmap**: 13 px cells with 3 px gaps and radius 3, Sunday-first weeks, Mon/Wed/Fri row labels and month labels. It scrolls horizontally and opens at today. Future days are outlined, not filled. The selected day gets an ink border, and the line above the grid reads "Xh Ym on Mar 4, 2026".
- **Tab bar**: white with a mist top border. The active icon and label are orange. Icons are Ionicons outlines.

## Notifications

The ongoing notification uses a white timer glyph (`modules/timer-service/.../pomodoru_timer_notification.xml`). Its title is the phase ("Focus", "Short break") and its body is the project name. The end alert reads "Focus done" or "Break over".
