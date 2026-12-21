import type { FocusSessionInput } from "@pomodoru/shared";

/** Unsynced focus sessions keyed by id: a re-emitted session (e.g. a new description) replaces the old one. */
export type Outbox = Readonly<Record<string, FocusSessionInput>>;

export const SYNC_BATCH_LIMIT = 200;

export function addToOutbox(outbox: Outbox, session: FocusSessionInput): Outbox {
  return { ...outbox, [session.id]: session };
}

/**
 * Drops only the synced ids whose entry is still the one that was sent, so a session re-emitted
 * while the request was in flight stays queued for the next sync.
 */
export function removeSynced(outbox: Outbox, sent: readonly FocusSessionInput[], syncedIds: readonly string[]): Outbox {
  const synced = new Set(syncedIds);
  const sentById = new Map(sent.map((session) => [session.id, session]));
  const next: Record<string, FocusSessionInput> = {};
  for (const [id, session] of Object.entries(outbox)) {
    if (synced.has(id) && sentById.get(id) === session) continue;
    next[id] = session;
  }
  return next;
}

/** The oldest sessions first, at most one request's worth. */
export function nextBatch(outbox: Outbox): FocusSessionInput[] {
  return Object.values(outbox)
    .sort((a, b) => a.endedAt - b.endedAt)
    .slice(0, SYNC_BATCH_LIMIT);
}
