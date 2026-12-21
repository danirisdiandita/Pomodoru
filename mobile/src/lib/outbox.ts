import type { FocusSessionInput } from "@pomodoru/shared";

/** Unsynced focus sessions keyed by id: a re-emitted session (e.g. a new description) replaces the old one. */
export type Outbox = Readonly<Record<string, FocusSessionInput>>;

export const SYNC_BATCH_LIMIT = 200;

export function addToOutbox(outbox: Outbox, session: FocusSessionInput): Outbox {
  return { ...outbox, [session.id]: session };
}

/**
 * Applies a 200 reply to the outbox. Sent sessions the server confirmed leave; sent sessions it
 * left out of `syncedIds` were refused for ownership and will never sync, so they come back as
 * `rejected` instead of being resent. A session re-emitted while the request was in flight is not
 * the one that was sent, so it stays queued either way.
 */
export function settleSync(
  outbox: Outbox,
  sent: readonly FocusSessionInput[],
  syncedIds: readonly string[],
): { outbox: Outbox; rejected: FocusSessionInput[] } {
  const synced = new Set(syncedIds);
  const next: Record<string, FocusSessionInput> = { ...outbox };
  const rejected: FocusSessionInput[] = [];
  for (const session of sent) {
    if (outbox[session.id] !== session) continue;
    delete next[session.id];
    if (!synced.has(session.id)) rejected.push(session);
  }
  return { outbox: next, rejected };
}

/** The oldest sessions first, at most one request's worth. */
export function nextBatch(outbox: Outbox): FocusSessionInput[] {
  return Object.values(outbox)
    .sort((a, b) => a.endedAt - b.endedAt)
    .slice(0, SYNC_BATCH_LIMIT);
}
