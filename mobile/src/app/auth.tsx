import { Redirect, useLocalSearchParams } from "expo-router";
import { useAcceptToken } from "@/hooks/useAuth";

/** `pomodoru://auth?token=…`: Android delivers the sign-in redirect as a deep link into the router. */
export default function AuthRedirectScreen() {
  const { token } = useLocalSearchParams<{ token?: string }>();
  useAcceptToken(token);
  return <Redirect href="/" />;
}
