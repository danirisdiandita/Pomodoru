import {
  addDays,
  computeStats,
  localDate,
  type FocusSession,
  type Project,
  type Stats,
  type TimerState,
} from "@pomodoru/shared";
import { describe, expect, it } from "vitest";
import { api, createProject, devLogin, projectBody, sessionBody } from "./helpers";

describe("me", () => {
  it("patches settings and rejects an unknown time zone", async () => {
    const { token } = await devLogin();
    const res = await api(token, "/me", { method: "PATCH", json: { timeZone: "Asia/Jakarta", focusMinutes: 50 } });
    expect(await res.json()).toMatchObject({ timeZone: "Asia/Jakarta", focusMinutes: 50, shortBreakMinutes: 5 });

    const bad = await api(token, "/me", { method: "PATCH", json: { timeZone: "Mars/Olympus" } });
    expect(bad.status).toBe(400);
    expect(await bad.json()).toEqual({ error: expect.any(String) });
    expect(await (await api(token, "/me")).json()).toMatchObject({ timeZone: "Asia/Jakarta" });
  });
});

describe("projects", () => {
  it("upserts idempotently and keeps createdAt", async () => {
    const { token } = await devLogin();
    const id = crypto.randomUUID();
    const first = (await (await api(token, `/projects/${id}`, { method: "PUT", json: projectBody() })).json()) as Project;
    const second = (await (
      await api(token, `/projects/${id}`, { method: "PUT", json: projectBody({ name: "Deep writing", weekdays: [0, 6] }) })
    ).json()) as Project;

    expect(second).toMatchObject({ id, name: "Deep writing", weekdays: [0, 6], archivedAt: null, createdAt: first.createdAt });
    const list = (await (await api(token, "/projects")).json()) as Project[];
    expect(list).toEqual([second]);
  });

  it("applies schema defaults", async () => {
    const { token } = await devLogin();
    const res = await api(token, `/projects/${crypto.randomUUID()}`, { method: "PUT", json: { name: "Reading" } });
    expect(await res.json()).toMatchObject({ description: "", targetMinutes: 120, weekdays: [1, 2, 3, 4, 5] });
  });

  it("archives on DELETE, idempotently, and keeps the project's sessions", async () => {
    const { token } = await devLogin();
    const id = await createProject(token);
    const session = sessionBody(id);
    await api(token, "/sessions/sync", { method: "POST", json: { sessions: [session] } });

    const archived = (await (await api(token, `/projects/${id}`, { method: "DELETE" })).json()) as Project;
    expect(archived.archivedAt).toEqual(expect.any(Number));
    const again = (await (await api(token, `/projects/${id}`, { method: "DELETE" })).json()) as Project;
    expect(again.archivedAt).toBe(archived.archivedAt);

    expect(await (await api(token, "/projects")).json()).toEqual([]);
    expect(await (await api(token, "/projects?includeArchived=1")).json()).toEqual([archived]);
    const sessions = (await (await api(token, "/sessions")).json()) as { items: FocusSession[] };
    expect(sessions.items.map((s) => s.id)).toEqual([session.id]);
  });

  it("never lets one user write another user's project", async () => {
    const owner = await devLogin();
    const intruder = await devLogin();
    const id = await createProject(owner.token, { name: "Mine" });

    const put = await api(intruder.token, `/projects/${id}`, { method: "PUT", json: projectBody({ name: "Stolen" }) });
    expect(put.status).toBe(409);
    expect(await put.json()).toEqual({ error: expect.any(String) });
    expect((await api(intruder.token, `/projects/${id}`, { method: "DELETE" })).status).toBe(404);

    const list = (await (await api(owner.token, "/projects")).json()) as Project[];
    expect(list).toMatchObject([{ id, name: "Mine", archivedAt: null }]);
    expect(await (await api(intruder.token, "/projects")).json()).toEqual([]);
  });

  it("rejects invalid input with 400 { error }", async () => {
    const { token } = await devLogin();
    const cases = [
      api(token, `/projects/${crypto.randomUUID()}`, { method: "PUT", json: projectBody({ name: "" }) }),
      api(token, `/projects/${crypto.randomUUID()}`, { method: "PUT", json: projectBody({ weekdays: [1, 1] }) }),
      api(token, `/projects/${crypto.randomUUID()}`, { method: "PUT", json: projectBody({ weekdays: [] }) }),
      api(token, "/projects/not-a-uuid", { method: "PUT", json: projectBody() }),
      api(token, `/projects/${crypto.randomUUID()}`, {
        method: "PUT",
        headers: { "content-type": "application/json" },
        body: "{not json",
      }),
    ];
    for (const res of await Promise.all(cases)) {
      expect(res.status).toBe(400);
      expect(await res.json()).toEqual({ error: expect.any(String) });
    }
  });
});

describe("sessions", () => {
  it("sync is an idempotent upsert by id", async () => {
    const { token } = await devLogin();
    const projectId = await createProject(token);
    const sessions = [sessionBody(projectId), sessionBody(projectId, { startedAt: Date.UTC(2026, 2, 11, 9), endedAt: Date.UTC(2026, 2, 11, 9, 25) })];

    const first = await (await api(token, "/sessions/sync", { method: "POST", json: { sessions } })).json();
    const second = await (await api(token, "/sessions/sync", { method: "POST", json: { sessions } })).json();
    expect(first).toEqual({ syncedIds: sessions.map((s) => s.id) });
    expect(second).toEqual(first);

    const list = (await (await api(token, "/sessions")).json()) as { items: FocusSession[] };
    expect(list.items.map((s) => s.id)).toEqual([sessions[1]!.id, sessions[0]!.id]);

    const described = { ...sessions[0]!, description: "outline done" };
    await api(token, "/sessions/sync", { method: "POST", json: { sessions: [described] } });
    const after = (await (await api(token, "/sessions")).json()) as { items: FocusSession[] };
    expect(after.items).toHaveLength(2);
    expect(after.items.find((s) => s.id === described.id)?.description).toBe("outline done");
  });

  it("reports sessions for projects the user does not own as not synced, and keeps the rest", async () => {
    const alice = await devLogin();
    const bob = await devLogin();
    const aliceProject = await createProject(alice.token);
    const bobProject = await createProject(bob.token);

    const good = sessionBody(bobProject);
    const foreign = sessionBody(aliceProject);
    const missing = sessionBody(crypto.randomUUID());
    const res = await api(bob.token, "/sessions/sync", { method: "POST", json: { sessions: [good, foreign, missing] } });
    expect(res.status).toBe(200);
    expect(await res.json()).toEqual({ syncedIds: [good.id] });
    expect(await (await api(alice.token, "/sessions")).json()).toEqual({ items: [], nextBefore: null });
  });

  it("never overwrites another user's session that reuses the id", async () => {
    const alice = await devLogin();
    const bob = await devLogin();
    const aliceProject = await createProject(alice.token);
    const bobProject = await createProject(bob.token);
    const original = sessionBody(aliceProject, { description: "alice" });
    await api(alice.token, "/sessions/sync", { method: "POST", json: { sessions: [original] } });

    const hijack = { ...original, projectId: bobProject, description: "bob" };
    const res = await api(bob.token, "/sessions/sync", { method: "POST", json: { sessions: [hijack] } });
    expect(await res.json()).toEqual({ syncedIds: [] });

    const aliceList = (await (await api(alice.token, "/sessions")).json()) as { items: FocusSession[] };
    expect(aliceList.items).toMatchObject([{ id: original.id, description: "alice", projectId: aliceProject }]);
    expect((await api(bob.token, `/sessions/${original.id}`, { method: "PATCH", json: { description: "x" } })).status).toBe(404);
  });

  it("computes localDate in the user's time zone at insert", async () => {
    const jakarta = await devLogin();
    const utc = await devLogin();
    await api(jakarta.token, "/me", { method: "PATCH", json: { timeZone: "Asia/Jakarta" } });
    // 2026-03-10 17:30 UTC is 2026-03-11 00:30 in Jakarta (UTC+7).
    const startedAt = Date.UTC(2026, 2, 10, 17, 30);
    for (const { token } of [jakarta, utc]) {
      const projectId = await createProject(token);
      await api(token, "/sessions/sync", {
        method: "POST",
        json: { sessions: [sessionBody(projectId, { startedAt, endedAt: startedAt + 1_500_000 })] },
      });
    }
    const date = async (token: string) =>
      ((await (await api(token, "/sessions")).json()) as { items: FocusSession[] }).items[0]!.localDate;
    expect(await date(jakarta.token)).toBe("2026-03-11");
    expect(await date(utc.token)).toBe("2026-03-10");
  });

  it("pages newest first with nextBefore", async () => {
    const { token } = await devLogin();
    const projectId = await createProject(token);
    const sessions = [0, 1, 2].map((day) =>
      sessionBody(projectId, { startedAt: Date.UTC(2026, 2, 10 + day, 9), endedAt: Date.UTC(2026, 2, 10 + day, 9, 25) }),
    );
    await api(token, "/sessions/sync", { method: "POST", json: { sessions } });

    const page1 = (await (await api(token, "/sessions?limit=2")).json()) as { items: FocusSession[]; nextBefore: number | null };
    expect(page1.items.map((s) => s.id)).toEqual([sessions[2]!.id, sessions[1]!.id]);
    expect(page1.nextBefore).toBe(sessions[1]!.startedAt);
    const page2 = (await (await api(token, `/sessions?limit=2&before=${page1.nextBefore}`)).json()) as {
      items: FocusSession[];
      nextBefore: number | null;
    };
    expect(page2).toEqual({ items: [expect.objectContaining({ id: sessions[0]!.id })], nextBefore: null });
    expect((await api(token, "/sessions?limit=101")).status).toBe(400);
  });

  it("PATCH updates the description", async () => {
    const { token } = await devLogin();
    const session = sessionBody(await createProject(token));
    await api(token, "/sessions/sync", { method: "POST", json: { sessions: [session] } });
    const res = await api(token, `/sessions/${session.id}`, { method: "PATCH", json: { description: "notes" } });
    expect(await res.json()).toMatchObject({ id: session.id, description: "notes", localDate: "2026-03-10" });
  });

  it("rejects a malformed batch with 400 { error }", async () => {
    const { token } = await devLogin();
    const projectId = await createProject(token);
    const res = await api(token, "/sessions/sync", {
      method: "POST",
      json: { sessions: [sessionBody(projectId, { focusedSeconds: 9999 })] },
    });
    expect(res.status).toBe(400);
    expect(await res.json()).toEqual({ error: expect.any(String) });
  });
});

describe("timer", () => {
  const idle = (updatedAt: number): TimerState => ({ status: "idle", completedFocusCount: 0, lastPhase: null, updatedAt });
  const running = (updatedAt: number, projectId: string): TimerState => ({
    status: "running",
    resumedAt: updatedAt,
    updatedAt,
    run: {
      id: crypto.randomUUID(),
      phase: "focus",
      projectId,
      startedAt: updatedAt,
      plannedSeconds: 1500,
      accumulatedSeconds: 0,
      description: null,
      completedFocusCount: 0,
    },
  });

  it("is last-writer-wins on updatedAt", async () => {
    const { token } = await devLogin();
    expect(await (await api(token, "/timer")).json()).toEqual({ state: null });

    const newer = running(2_000, crypto.randomUUID());
    expect(await (await api(token, "/timer", { method: "PUT", json: { state: newer } })).json()).toEqual({ state: newer });

    const stale = await api(token, "/timer", { method: "PUT", json: { state: idle(1_000) } });
    expect(await stale.json()).toEqual({ state: newer });
    const tie = await api(token, "/timer", { method: "PUT", json: { state: idle(2_000) } });
    expect(await tie.json()).toEqual({ state: newer });
    expect(await (await api(token, "/timer")).json()).toEqual({ state: newer });

    const latest = idle(3_000);
    expect(await (await api(token, "/timer", { method: "PUT", json: { state: latest } })).json()).toEqual({ state: latest });
  });

  it("rejects an invalid state", async () => {
    const { token } = await devLogin();
    const res = await api(token, "/timer", { method: "PUT", json: { state: { status: "running", updatedAt: 1 } } });
    expect(res.status).toBe(400);
    expect(await res.json()).toEqual({ error: expect.any(String) });
  });
});

describe("stats", () => {
  it("matches computeStats over the user's sessions, with today in the user's time zone", async () => {
    const { token } = await devLogin();
    await api(token, "/me", { method: "PATCH", json: { timeZone: "Asia/Jakarta" } });
    const everyDay = [0, 1, 2, 3, 4, 5, 6];
    const writing = await createProject(token, { targetMinutes: 60, weekdays: everyDay });
    const reading = await createProject(token, { targetMinutes: 30, weekdays: everyDay });
    const archived = await createProject(token, { targetMinutes: 500, weekdays: everyDay });
    await api(token, `/projects/${archived}`, { method: "DELETE" });

    const today = localDate(Date.now(), "Asia/Jakarta");
    // Noon UTC is 19:00 in Jakarta, so each session lands on its UTC calendar day.
    const at = (date: string) => Date.parse(`${date}T12:00:00Z`);
    const session = (projectId: string, date: string, minutes: number) =>
      sessionBody(projectId, { startedAt: at(date), endedAt: at(date) + minutes * 60_000, plannedSeconds: minutes * 60, focusedSeconds: minutes * 60 });
    const seeded = [
      session(writing, addDays(today, -3), 60),
      session(reading, addDays(today, -3), 30),
      session(writing, addDays(today, -2), 20),
      session(writing, addDays(today, -1), 50),
      session(reading, addDays(today, -1), 40),
      session(writing, today, 45),
      session(archived, today, 10),
    ];
    const synced = await (await api(token, "/sessions/sync", { method: "POST", json: { sessions: seeded } })).json();
    expect(synced).toEqual({ syncedIds: seeded.map((s) => s.id) });

    const year = Number(today.slice(0, 4));
    const res = await api(token, `/stats?year=${year}`);
    expect(res.status).toBe(200);
    const stats = (await res.json()) as Stats;

    const projectsRes = (await (await api(token, "/projects?includeArchived=1")).json()) as Project[];
    expect(stats).toEqual(
      computeStats({
        sessions: seeded.map((s) => ({ projectId: s.projectId, focusedSeconds: s.focusedSeconds, localDate: localDate(s.startedAt, "Asia/Jakarta") })),
        projects: projectsRes,
        year,
        today,
      }),
    );

    // Overall target is 90 (the archived project does not count): day -3 hits, -2 misses, -1 hits, today is not yet hit.
    expect(stats.currentStreak).toBe(1);
    expect(stats.longestStreak).toBe(1);
    const day = (date: string) => stats.days.find((d) => d.date === date);
    expect(day(today)).toEqual({ date: today, minutes: 55, target: 90, level: 2 });
    if (addDays(today, -1).startsWith(String(year))) {
      expect(day(addDays(today, -1))).toEqual({ date: addDays(today, -1), minutes: 90, target: 90, level: 4 });
    }

    const perProject = (await (await api(token, `/stats?year=${year}&projectId=${writing}`)).json()) as Stats;
    expect(day(today)?.minutes).toBe(55);
    expect(perProject.days.find((d) => d.date === today)).toEqual({ date: today, minutes: 45, target: 60, level: 3 });
  });

  it("validates the query and the project", async () => {
    const { token } = await devLogin();
    const missingYear = await api(token, "/stats");
    expect(missingYear.status).toBe(400);
    expect(await missingYear.json()).toEqual({ error: expect.any(String) });
    expect((await api(token, `/stats?year=2026&projectId=${crypto.randomUUID()}`)).status).toBe(404);
  });
});
