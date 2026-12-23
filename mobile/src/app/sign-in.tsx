import { StyleSheet, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { Button, ErrorText, Field, Text } from "@/components/ui";
import { useAuth, useLoadDemoData, useSignIn } from "@/hooks/useAuth";
import { useApiBaseUrl } from "@/hooks/usePreferences";
import { colors, radius, space } from "@/theme";

export default function SignInScreen() {
  const signIn = useSignIn();
  const loadDemo = useLoadDemoData();
  const api = useApiBaseUrl();
  const { sessionExpired } = useAuth();

  return (
    <SafeAreaView style={styles.screen}>
      <View style={styles.hero}>
        <Text variant="eyebrow" color={colors.flame}>
          Pomodoru
        </Text>
        <Text variant="title" style={styles.headline}>
          Focus in tomatoes, see your year in orange.
        </Text>
        <Text color={colors.stone}>
          Sign in with Google to keep your timer, projects and heatmap in step with the desktop app.
        </Text>
      </View>

      <View style={styles.actions}>
        {sessionExpired ? (
          <View style={styles.expired}>
            <Text variant="label">Your session expired</Text>
            <Text variant="caption" color={colors.stone}>
              Sign in again to sync. Your timer and unsynced sessions are kept on this phone.
            </Text>
          </View>
        ) : null}
        <Button label="Sign in with Google" busy={signIn.isPending} onPress={() => signIn.mutate()} />
        <ErrorText error={signIn.error} />
        {signIn.data === null && !signIn.isPending ? (
          <Text variant="caption" color={colors.stone}>
            Sign-in was cancelled.
          </Text>
        ) : null}
        <Field
          label="Server"
          value={api.override ?? ""}
          placeholder={api.defaultUrl}
          onChangeText={api.set}
          autoCapitalize="none"
          autoCorrect={false}
          keyboardType="url"
          hint="Leave empty for the default. On a phone use your computer's LAN address, or adb reverse with http://localhost:8787."
        />
        {__DEV__ ? <Button label="Use offline demo data" kind="ghost" onPress={loadDemo} /> : null}
      </View>
    </SafeAreaView>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: colors.cream, padding: space.xxl, justifyContent: "space-between" },
  hero: { marginTop: space.xxxl * 2, gap: space.lg },
  headline: { fontSize: 40, lineHeight: 46 },
  actions: { gap: space.md },
  expired: { gap: space.xs, padding: space.lg, borderRadius: radius.card, backgroundColor: colors.marigold },
});
