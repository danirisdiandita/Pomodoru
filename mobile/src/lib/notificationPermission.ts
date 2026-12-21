import { PermissionsAndroid, Platform } from "react-native";

/** Android 13+ hides the countdown and the end alert until POST_NOTIFICATIONS is granted. */
export async function ensureNotificationPermission(): Promise<void> {
  if (Platform.OS !== "android" || Platform.Version < 33) return;
  const permission = PermissionsAndroid.PERMISSIONS.POST_NOTIFICATIONS;
  if (await PermissionsAndroid.check(permission)) return;
  await PermissionsAndroid.request(permission);
}
