import * as Linking from "expo-linking";
import * as WebBrowser from "expo-web-browser";
import { apiBaseUrl } from "@/state/stores";

const REDIRECT = "pomodoru://auth";

/** Opens `/auth/login` in a browser tab and resolves with the token the backend redirects back with, or null if cancelled. */
export async function signInWithBrowser(): Promise<string | null> {
  const url = `${apiBaseUrl()}/auth/login?redirect=${encodeURIComponent(REDIRECT)}`;
  const result = await WebBrowser.openAuthSessionAsync(url, REDIRECT);
  if (result.type !== "success") return null;
  const token = Linking.parse(result.url).queryParams?.token;
  return typeof token === "string" && token.length > 0 ? token : null;
}
