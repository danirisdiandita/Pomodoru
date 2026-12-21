import * as Linking from "expo-linking";
import { tokenStore } from "@/state/stores";

/**
 * Android can hand the sign-in redirect `pomodoru://auth?token=…` to the router as a deep link as
 * well as to the auth session. Keep its token and open the start screen instead of an `auth` route.
 */
export function redirectSystemPath({ path }: { path: string; initial: boolean }): string {
  try {
    const { hostname, path: route, queryParams } = Linking.parse(path);
    if (hostname !== "auth" && route !== "auth") return path;
    const token = queryParams?.token;
    if (typeof token === "string" && token.length > 0) tokenStore.set(token);
    return "/";
  } catch {
    return path;
  }
}
