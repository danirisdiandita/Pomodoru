import { StyleSheet, View } from "react-native";
import { useSyncSessions } from "@/hooks/useSyncSessions";
import { colors, radius, space } from "@/theme";
import { Button, ErrorText, Text } from "./ui";

export function UnsyncedBanner() {
  const { unsynced, isSyncing, error, sync } = useSyncSessions();
  if (unsynced === 0) return null;
  return (
    <View style={styles.banner}>
      <View style={styles.copy}>
        <Text variant="label">
          You have {unsynced} unsynced {unsynced === 1 ? "session" : "sessions"}
        </Text>
        <ErrorText error={error} />
      </View>
      <Button label="Sync" kind="secondary" busy={isSyncing} onPress={sync} style={styles.button} />
    </View>
  );
}

const styles = StyleSheet.create({
  banner: {
    flexDirection: "row",
    alignItems: "center",
    gap: space.md,
    padding: space.lg,
    borderRadius: radius.card,
    backgroundColor: colors.marigold,
  },
  copy: { flex: 1, gap: space.xs },
  button: { minHeight: 40, paddingHorizontal: space.lg },
});
