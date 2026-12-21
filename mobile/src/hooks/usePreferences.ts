import { onlineManager } from "@tanstack/react-query";
import { useSyncExternalStore } from "react";
import { useStore } from "@/state/persisted";
import { DEFAULT_API_URL, preferencesStore } from "@/state/stores";

export function useApiBaseUrl() {
  const { apiBaseUrl } = useStore(preferencesStore);
  return {
    override: apiBaseUrl,
    effective: apiBaseUrl ?? DEFAULT_API_URL,
    defaultUrl: DEFAULT_API_URL,
    set: (url: string | null) =>
      preferencesStore.set((prefs) => ({ ...prefs, apiBaseUrl: url?.trim() ? url.trim() : null })),
  };
}

/** The project the timer starts focus runs on, remembered across launches. */
export function useSelectedProjectId() {
  const { projectId } = useStore(preferencesStore);
  return [projectId, (id: string | null) => preferencesStore.set((prefs) => ({ ...prefs, projectId: id }))] as const;
}

export function useOnline(): boolean {
  return useSyncExternalStore(
    (listener) => onlineManager.subscribe(listener),
    () => onlineManager.isOnline(),
  );
}
