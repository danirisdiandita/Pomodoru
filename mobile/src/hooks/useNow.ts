import { useEffect, useState } from "react";
import { AppState } from "react-native";

/** The current time, re-rendered every second only while `active` and the app is in the foreground. */
export function useNow(active: boolean): number {
  const [now, setNow] = useState(Date.now);
  const [foreground, setForeground] = useState(AppState.currentState === "active");

  useEffect(() => {
    const subscription = AppState.addEventListener("change", (status) => setForeground(status === "active"));
    return () => subscription.remove();
  }, []);

  useEffect(() => {
    setNow(Date.now());
    if (!active || !foreground) return;
    const interval = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(interval);
  }, [active, foreground]);

  return now;
}
