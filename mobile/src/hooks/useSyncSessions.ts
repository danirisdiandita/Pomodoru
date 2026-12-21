import { useMutation, useQueryClient } from "@tanstack/react-query";
import { nextBatch, settleSync } from "@/lib/outbox";
import { syncSessions } from "@/services/sessionsService";
import { useStore } from "@/state/persisted";
import { outboxStore, rejectedStore } from "@/state/stores";
import { useAuth } from "./useAuth";
import { queryKeys } from "./queryKeys";

let inFlight: Promise<void> | null = null;

/** Drains the outbox in batches. One drain at a time across every screen that asks. */
function drainOutbox(): Promise<void> {
  inFlight ??= (async () => {
    try {
      for (let batch = nextBatch(outboxStore.get()); batch.length > 0; batch = nextBatch(outboxStore.get())) {
        const { syncedIds } = await syncSessions(batch);
        const settled = settleSync(outboxStore.get(), batch, syncedIds);
        outboxStore.set(settled.outbox);
        if (settled.rejected.length > 0) rejectedStore.set((rejected) => [...rejected, ...settled.rejected]);
      }
    } finally {
      inFlight = null;
    }
  })();
  return inFlight;
}

export function useSyncSessions() {
  const queryClient = useQueryClient();
  const { signedIn } = useAuth();
  const unsynced = Object.keys(useStore(outboxStore)).length;
  const mutation = useMutation({
    mutationKey: ["sync-sessions"],
    mutationFn: drainOutbox,
    onSettled: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: queryKeys.allStats }),
        queryClient.invalidateQueries({ queryKey: queryKeys.allSessions }),
      ]),
  });
  return {
    unsynced,
    isSyncing: mutation.isPending,
    error: mutation.error,
    sync() {
      if (signedIn && Object.keys(outboxStore.get()).length > 0) mutation.mutate();
    },
  };
}

/** Sessions the server refused; shown in Settings so the user can see and discard them. */
export function useRejectedSessions() {
  const rejected = useStore(rejectedStore);
  return { count: rejected.length, discard: () => rejectedStore.set([]) };
}
