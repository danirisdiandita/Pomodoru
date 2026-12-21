import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { buildDemoData } from "@/lib/demo";
import { signInWithBrowser } from "@/services/authService";
import { useStore } from "@/state/persisted";
import { tokenStore } from "@/state/stores";
import { queryKeys } from "./queryKeys";

export function useAuth() {
  const token = useStore(tokenStore);
  return { signedIn: token !== null };
}

export function useSignIn() {
  return useMutation({
    mutationKey: ["sign-in"],
    networkMode: "always",
    mutationFn: signInWithBrowser,
    onSuccess: (token) => {
      if (token) tokenStore.set(token);
    },
  });
}

/** Stores a token that arrived through the `pomodoru://auth` deep link. */
export function useAcceptToken(token: string | undefined) {
  useEffect(() => {
    if (token) tokenStore.set(token);
  }, [token]);
}

/** Keeps the timer and the unsynced outbox: they belong to the device, and sync on the next sign-in. */
export function useSignOut() {
  const queryClient = useQueryClient();
  return () => {
    tokenStore.set(null);
    queryClient.clear();
  };
}

/**
 * Development only: signs in with a placeholder token and fills the query cache with fixtures, so
 * the app can be exercised offline before the backend exists. A real backend answers 401 and signs out.
 */
export function useLoadDemoData() {
  const queryClient = useQueryClient();
  return () => {
    const now = Date.now();
    const timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone ?? "UTC";
    const demo = buildDemoData(now, timeZone);
    const year = new Date(now).getFullYear();
    queryClient.setQueryData(queryKeys.me, demo.me);
    queryClient.setQueryData(queryKeys.projects, demo.projects);
    for (const { projectId, stats } of demo.stats) queryClient.setQueryData(queryKeys.stats(year, projectId), stats);
    queryClient.setQueryData(queryKeys.sessions(null), {
      pages: [{ items: demo.sessions, nextBefore: null }],
      pageParams: [undefined],
    });
    tokenStore.set("demo-offline-token");
  };
}
