import { Alert, Pressable, StyleSheet, View } from "react-native";
import { UnsyncedBanner } from "@/components/UnsyncedBanner";
import { Button, Card, Field, Screen, Text } from "@/components/ui";
import { useSignOut } from "@/hooks/useAuth";
import { useMe, useTimerSettings, useUpdateSettings } from "@/hooks/useMe";
import { useApiBaseUrl } from "@/hooks/usePreferences";
import { useRejectedSessions, useSyncSessions } from "@/hooks/useSyncSessions";
import { colors, radius, space } from "@/theme";

type DurationKey = keyof ReturnType<typeof useTimerSettings>["durations"];

const ROWS: { key: DurationKey; label: string; unit: string }[] = [
  { key: "focusMinutes", label: "Focus", unit: "min" },
  { key: "shortBreakMinutes", label: "Short break", unit: "min" },
  { key: "longBreakMinutes", label: "Long break", unit: "min" },
  { key: "longBreakEvery", label: "Long break every", unit: "focus runs" },
];

export default function SettingsScreen() {
  const me = useMe();
  const { durations, pending } = useTimerSettings();
  const settings = useUpdateSettings();
  const api = useApiBaseUrl();
  const signOut = useSignOut();
  const { unsynced } = useSyncSessions();
  const rejected = useRejectedSessions();

  const confirmSignOut = () =>
    unsynced > 0
      ? Alert.alert("Sign out?", `${unsynced} unsynced sessions stay on this phone and sync after you sign in again.`, [
          { text: "Cancel", style: "cancel" },
          { text: "Sign out", style: "destructive", onPress: signOut },
        ])
      : signOut();

  return (
    <Screen eyebrow="Settings" title={me.data?.name ?? me.data?.email ?? "Settings"}>
      <UnsyncedBanner />
      {rejected.count > 0 ? (
        <Card>
          <Text variant="label">
            {rejected.count} {rejected.count === 1 ? "session" : "sessions"} couldn't sync
          </Text>
          <Text variant="caption" color={colors.stone}>
            The server refused them, usually because their project belongs to another account. They won't be retried.
          </Text>
          <Button label="Discard" kind="secondary" onPress={rejected.discard} />
        </Card>
      ) : null}

      <Card>
        <Text variant="subheading">Timer</Text>
        {ROWS.map(({ key, label, unit }) => (
          <View key={key} style={styles.row}>
            <View style={styles.grow}>
              <Text>{label}</Text>
              <Text variant="caption" color={colors.driftwood}>
                {durations[key]} {unit}
              </Text>
            </View>
            <Stepper label={`Decrease ${label}`} symbol="−" onPress={() => settings.step(key, -1)} />
            <Stepper label={`Increase ${label}`} symbol="+" onPress={() => settings.step(key, 1)} />
          </View>
        ))}
        {pending ? (
          <Text variant="caption" color={colors.driftwood}>
            Saved on this phone. Syncs when the server is reachable.
          </Text>
        ) : null}
      </Card>

      <Card>
        <Text variant="subheading">Server</Text>
        <Field
          label="API base URL"
          value={api.override ?? ""}
          placeholder={api.defaultUrl}
          onChangeText={api.set}
          autoCapitalize="none"
          autoCorrect={false}
          keyboardType="url"
          hint={`Using ${api.effective}. Emulator: http://10.0.2.2:8787. Phone: your computer's LAN address, or adb reverse tcp:8787 tcp:8787 with http://localhost:8787.`}
        />
      </Card>

      <Card>
        <Text variant="subheading">Account</Text>
        {me.data ? <Text color={colors.stone}>{me.data.email}</Text> : null}
        <Button label="Sign out" kind="secondary" onPress={confirmSignOut} />
      </Card>
    </Screen>
  );
}

function Stepper({ label, symbol, onPress }: { label: string; symbol: string; onPress: () => void }) {
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={label} onPress={onPress} style={styles.stepper} hitSlop={6}>
      <Text variant="subheading">{symbol}</Text>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: space.md },
  grow: { flex: 1 },
  stepper: {
    width: 40,
    height: 40,
    borderRadius: radius.control,
    borderWidth: 1,
    borderColor: colors.bone,
    alignItems: "center",
    justifyContent: "center",
  },
});
