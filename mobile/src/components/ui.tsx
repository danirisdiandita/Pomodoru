import type { ReactNode } from "react";
import {
  ActivityIndicator,
  Pressable,
  ScrollView,
  StyleSheet,
  Text as RNText,
  TextInput,
  View,
  type StyleProp,
  type TextInputProps,
  type TextStyle,
  type ViewStyle,
} from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { colors, radius, shadow, space, type } from "@/theme";

type TextVariant = keyof typeof type;

export function Text({
  variant = "body",
  color = colors.ink,
  style,
  children,
  ...rest
}: {
  variant?: TextVariant;
  color?: string;
  style?: StyleProp<TextStyle>;
  children: ReactNode;
  numberOfLines?: number;
}) {
  return (
    <RNText style={[type[variant], { color }, style]} {...rest}>
      {children}
    </RNText>
  );
}

export function Screen({ title, eyebrow, children }: { title: string; eyebrow?: string; children: ReactNode }) {
  return (
    <SafeAreaView edges={["top"]} style={styles.screen}>
      <ScrollView contentContainerStyle={styles.content} keyboardShouldPersistTaps="handled">
        {eyebrow ? (
          <Text variant="eyebrow" color={colors.flame}>
            {eyebrow}
          </Text>
        ) : null}
        <Text variant="title" style={styles.title}>
          {title}
        </Text>
        {children}
      </ScrollView>
    </SafeAreaView>
  );
}

export function Card({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) {
  return <View style={[styles.card, style]}>{children}</View>;
}

type ButtonKind = "primary" | "secondary" | "ghost";

export function Button({
  label,
  onPress,
  kind = "primary",
  disabled = false,
  busy = false,
  style,
}: {
  label: string;
  onPress: () => void;
  kind?: ButtonKind;
  disabled?: boolean;
  busy?: boolean;
  style?: StyleProp<ViewStyle>;
}) {
  const inactive = disabled || busy;
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ disabled: inactive }}
      disabled={inactive}
      onPress={onPress}
      style={({ pressed }) => [
        styles.button,
        buttonKinds[kind],
        pressed && kind === "primary" && { backgroundColor: colors.flamePressed },
        pressed && kind !== "primary" && { opacity: 0.7 },
        inactive && { opacity: 0.5 },
        style,
      ]}
    >
      {busy ? (
        <ActivityIndicator color={kind === "primary" ? colors.paper : colors.flame} />
      ) : (
        <Text variant="label" color={kind === "primary" ? colors.paper : kind === "ghost" ? colors.flame : colors.ink}>
          {label}
        </Text>
      )}
    </Pressable>
  );
}

const buttonKinds = StyleSheet.create({
  primary: { backgroundColor: colors.flame, ...shadow.button },
  secondary: { backgroundColor: colors.paper, borderWidth: 1, borderColor: colors.bone },
  ghost: { backgroundColor: "transparent", paddingHorizontal: space.sm },
});

export function Chip({ label, selected, onPress }: { label: string; selected: boolean; onPress: () => void }) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ selected }}
      onPress={onPress}
      style={[styles.chip, selected && styles.chipSelected]}
    >
      <Text variant="label" color={selected ? colors.paper : colors.ironwood}>
        {label}
      </Text>
    </Pressable>
  );
}

export function Field({ label, hint, ...input }: TextInputProps & { label: string; hint?: string }) {
  return (
    <View style={styles.field}>
      <Text variant="label" color={colors.ironwood}>
        {label}
      </Text>
      <TextInput placeholderTextColor={colors.driftwood} {...input} style={[styles.input, input.style]} />
      {hint ? (
        <Text variant="caption" color={colors.driftwood}>
          {hint}
        </Text>
      ) : null}
    </View>
  );
}

export function ErrorText({ error }: { error: unknown }) {
  if (!error) return null;
  return (
    <Text variant="caption" color={colors.flamePressed}>
      {error instanceof Error ? error.message : String(error)}
    </Text>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: colors.cream },
  content: { padding: space.xl, paddingBottom: space.xxxl * 2, gap: space.lg },
  title: { marginBottom: space.xs },
  card: {
    backgroundColor: colors.paper,
    borderRadius: radius.card,
    padding: space.xl,
    gap: space.md,
    ...shadow.card,
  },
  button: {
    minHeight: 48,
    paddingVertical: 12,
    paddingHorizontal: space.xxl,
    borderRadius: radius.control,
    alignItems: "center",
    justifyContent: "center",
  },
  chip: {
    paddingVertical: space.sm,
    paddingHorizontal: space.lg,
    borderRadius: radius.pill,
    backgroundColor: colors.paper,
    borderWidth: 1,
    borderColor: colors.bone,
  },
  chipSelected: { backgroundColor: colors.ink, borderColor: colors.ink },
  field: { gap: space.sm },
  input: {
    backgroundColor: colors.paper,
    borderWidth: 1,
    borderColor: colors.bone,
    borderRadius: radius.control,
    paddingVertical: 12,
    paddingHorizontal: space.lg,
    color: colors.ink,
    ...type.body,
  },
});
