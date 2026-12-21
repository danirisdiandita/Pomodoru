import type { FocusSessionInput } from "@pomodoru/shared";
import { describe, expect, it } from "vitest";
import { addToOutbox, nextBatch, settleSync, SYNC_BATCH_LIMIT, type Outbox } from "./outbox";

const session = (n: number, description: string | null = null): FocusSessionInput => ({
  id: `00000000-0000-4000-8000-${String(n).padStart(12, "0")}`,
  projectId: "11111111-1111-4111-8111-111111111111",
  startedAt: n * 1000,
  endedAt: n * 1000 + 1500,
  plannedSeconds: 1500,
  focusedSeconds: 1500,
  status: "completed",
  description,
});

describe("outbox", () => {
  it("replaces a re-emitted session instead of queueing it twice", () => {
    const outbox = addToOutbox(addToOutbox({}, session(1)), session(1, "wrote tests"));
    expect(Object.keys(outbox)).toHaveLength(1);
    expect(nextBatch(outbox)[0]?.description).toBe("wrote tests");
  });

  it("removes confirmed ids and leaves unsent sessions queued", () => {
    const sent = [session(1)];
    const outbox = [...sent, session(2)].reduce<Outbox>(addToOutbox, {});
    const settled = settleSync(outbox, sent, [sent[0]!.id]);
    expect(Object.keys(settled.outbox)).toEqual([session(2).id]);
    expect(settled.rejected).toEqual([]);
  });

  it("moves sent sessions missing from syncedIds to rejected instead of resending them", () => {
    const sent = [session(1), session(2)];
    const outbox = sent.reduce<Outbox>(addToOutbox, {});
    const settled = settleSync(outbox, sent, [sent[0]!.id]);
    expect(settled.outbox).toEqual({});
    expect(settled.rejected.map((s) => s.id)).toEqual([sent[1]!.id]);
  });

  it("keeps a session that changed while its sync was in flight", () => {
    const sent = [session(1)];
    const edited = addToOutbox(addToOutbox({}, sent[0]!), session(1, "edited"));
    const settled = settleSync(edited, sent, []);
    expect(nextBatch(settled.outbox)[0]?.description).toBe("edited");
    expect(settled.rejected).toEqual([]);
  });

  it("sends the oldest sessions first, capped per request", () => {
    let outbox: Outbox = {};
    for (let n = SYNC_BATCH_LIMIT + 10; n > 0; n--) outbox = addToOutbox(outbox, session(n));
    const batch = nextBatch(outbox);
    expect(batch).toHaveLength(SYNC_BATCH_LIMIT);
    expect(batch[0]?.startedAt).toBe(1000);
  });
});
