import NetInfo from "@react-native-community/netinfo";
import { createAsyncStoragePersister } from "@tanstack/query-async-storage-persister";
import { focusManager, MutationCache, onlineManager, QueryCache, QueryClient } from "@tanstack/react-query";
import Storage from "expo-sqlite/kv-store";
import { AppState } from "react-native";
import { ApiError } from "@/services/apiClient";
import { sessionExpiredStore, tokenStore } from "@/state/stores";

// Refetch when the app comes back to the foreground instead of polling (docs/architecture.md, Sync model).
focusManager.setEventListener((setFocused) => {
  const subscription = AppState.addEventListener("change", (status) => setFocused(status === "active"));
  return () => subscription.remove();
});

onlineManager.setEventListener((setOnline) =>
  NetInfo.addEventListener((state) => setOnline(state.isConnected !== false)),
);

function signOutOnUnauthorized(error: unknown) {
  if (!(error instanceof ApiError) || !error.isUnauthorized || tokenStore.get() === null) return;
  sessionExpiredStore.set(true);
  tokenStore.set(null);
}

const DAY = 24 * 60 * 60 * 1000;

export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: signOutOnUnauthorized }),
  mutationCache: new MutationCache({ onError: signOutOnUnauthorized }),
  defaultOptions: {
    queries: {
      // Long enough that switching apps back and forth doesn't refetch everything, short enough to stay current.
      staleTime: 60_000,
      gcTime: 30 * DAY,
      retry: 1,
    },
    mutations: { retry: 0 },
  },
});

export const queryPersister = createAsyncStoragePersister({ storage: Storage, key: "pomodoru.query-cache" });

export const persistOptions = {
  persister: queryPersister,
  maxAge: 30 * DAY,
  buster: "1",
  dehydrateOptions: {
    // The server timer is reconciled into local storage; caching it too would only go stale.
    shouldDehydrateQuery: (query: { queryKey: readonly unknown[]; state: { status: string } }) =>
      query.state.status === "success" && query.queryKey[0] !== "timer",
  },
};
