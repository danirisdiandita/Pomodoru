import { describe, expect, it } from "vitest";
import {
  AuthLoginQuery,
  FocusSessionInput,
  ProjectInput,
  ProjectsListQuery,
  SessionsListQuery,
  SessionsSyncBody,
  StatsQuery,
  TimerState,
  UserPatch,
} from "./schemas";
import { initialTimerState } from "./timer";

const session = {
  id: "0b5e0a52-7f43-4c3e-9b7a-3f1f6d1c2a10",
  projectId: "5d9a3c1e-2b4f-4a6d-8e7c-1a2b3c4d5e6f",
  startedAt: 1_000,
  endedAt: 61_000,
  plannedSeconds: 1500,
  focusedSeconds: 60,
  status: "abandoned",
  description: null,
};

describe("request schemas", () => {
  it("fills project defaults", () => {
    expect(ProjectInput.parse({ name: " Writing " })).toEqual({
      name: "Writing",
      description: "",
      targetMinutes: 120,
      weekdays: [1, 2, 3, 4, 5],
    });
  });

  it("rejects empty, duplicate or out-of-range weekdays", () => {
    expect(ProjectInput.safeParse({ name: "x", weekdays: [] }).success).toBe(false);
    expect(ProjectInput.safeParse({ name: "x", weekdays: [1, 1] }).success).toBe(false);
    expect(ProjectInput.safeParse({ name: "x", weekdays: [7] }).success).toBe(false);
  });

  it("rejects an unknown time zone in a user patch", () => {
    expect(UserPatch.safeParse({ timeZone: "Asia/Jakarta" }).success).toBe(true);
    expect(UserPatch.safeParse({ timeZone: "Nowhere/Town" }).success).toBe(false);
  });

  it("rejects a session that focused longer than planned", () => {
    expect(FocusSessionInput.safeParse(session).success).toBe(true);
    expect(FocusSessionInput.safeParse({ ...session, focusedSeconds: 1501 }).success).toBe(false);
  });

  it("caps a sync batch at 200 sessions", () => {
    expect(SessionsSyncBody.safeParse({ sessions: Array(200).fill(session) }).success).toBe(true);
    expect(SessionsSyncBody.safeParse({ sessions: Array(201).fill(session) }).success).toBe(false);
  });

  it("coerces query strings", () => {
    expect(SessionsListQuery.parse({})).toEqual({ limit: 30 });
    expect(SessionsListQuery.parse({ before: "1700000000000", limit: "5" })).toEqual({ before: 1_700_000_000_000, limit: 5 });
    expect(SessionsListQuery.safeParse({ limit: "101" }).success).toBe(false);
    expect(StatsQuery.parse({ year: "2026" })).toEqual({ year: 2026 });
    expect(ProjectsListQuery.parse({})).toEqual({ includeArchived: false });
    expect(ProjectsListQuery.parse({ includeArchived: "1" })).toEqual({ includeArchived: true });
  });

  it("only allows app redirects", () => {
    expect(AuthLoginQuery.safeParse({ redirect: "pomodoru://auth" }).success).toBe(true);
    expect(AuthLoginQuery.safeParse({ redirect: "http://127.0.0.1:4567/callback" }).success).toBe(true);
    expect(AuthLoginQuery.safeParse({ redirect: "https://evil.example" }).success).toBe(false);
  });

  it("round-trips the initial timer state", () => {
    const state = initialTimerState(1_000);
    expect(TimerState.parse(JSON.parse(JSON.stringify(state)))).toEqual(state);
  });
});
