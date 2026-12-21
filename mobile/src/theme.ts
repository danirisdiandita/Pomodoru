import type { TextStyle, ViewStyle } from "react-native";

export const colors = {
  flame: "#fa5d00",
  flamePressed: "#e15400",
  marigold: "#fee3b5",
  parchment: "#e3d6c5",
  ink: "#1d1e1c",
  paper: "#ffffff",
  cream: "#fff8f1",
  mist: "#d9d9d9",
  stone: "#615f5c",
  driftwood: "#8e8b87",
  ironwood: "#4a4a47",
  bone: "#c0bbb6",
  smoke: "#a5a19c",
} as const;

/** Heatmap levels 0..4 from docs/architecture.md. */
export const heatmapRamp = ["#f3ebe2", "#fee3b5", "#fdb877", "#fb8a3c", "#fa5d00"] as const;

export const fonts = {
  regular: "Inter_400Regular",
  medium: "Inter_500Medium",
  semibold: "Inter_600SemiBold",
  bold: "Inter_700Bold",
  display: "Fraunces_400Regular",
  displayBold: "Fraunces_600SemiBold",
} as const;

export const space = { xs: 4, sm: 8, md: 12, lg: 16, xl: 20, xxl: 24, xxxl: 32 } as const;

export const radius = { control: 16, card: 20, pill: 999 } as const;

const tracking = (size: number) => size * 0.015;

export const type = {
  caption: { fontFamily: fonts.medium, fontSize: 13, lineHeight: 18, letterSpacing: 0.2 },
  body: { fontFamily: fonts.regular, fontSize: 16, lineHeight: 22, letterSpacing: tracking(16) },
  label: { fontFamily: fonts.semibold, fontSize: 14, lineHeight: 18, letterSpacing: tracking(14) },
  eyebrow: {
    fontFamily: fonts.semibold,
    fontSize: 13,
    lineHeight: 16,
    letterSpacing: 0.6,
    textTransform: "uppercase",
  },
  subheading: { fontFamily: fonts.semibold, fontSize: 18, lineHeight: 25, letterSpacing: 0.27 },
  heading: { fontFamily: fonts.semibold, fontSize: 24, lineHeight: 30, letterSpacing: 0.36 },
  title: { fontFamily: fonts.display, fontSize: 34, lineHeight: 40, letterSpacing: 0 },
  countdown: { fontFamily: fonts.display, fontSize: 84, lineHeight: 96, letterSpacing: 0 },
} as const satisfies Record<string, TextStyle>;

export const shadow = {
  button: { elevation: 2, shadowColor: "#000000" },
  card: { elevation: 6, shadowColor: colors.parchment },
} as const satisfies Record<string, ViewStyle>;
