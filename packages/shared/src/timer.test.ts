import { describe, expect, it } from "vitest";
import type { Phase, TimerState } from "./schemas";
import {
  elapsedSeconds,
  initialTimerState,
  nextPhase,
  reduce,
  remainingSeconds,
  type TimerEvent,
} from "./timer";

const RUN_ID = "0b5e0a52-7f43-4c3e-9b7a-3f1f6d1c2a10";
const PROJECT_ID = "5d9a3c1e-2b4f-4a6d-8e7c-1a2b3c4d5e6f";
const T0 = 1_700_000_000_000;
const s = (seconds: number) => T0 + seconds * 1000;

function startEvent(phase: Phase = "focus", plannedSeconds = 1500, at = T0): TimerEvent {
  return {
    type: "start",
    at,
    id: RUN_ID,
    phase,
    projectId: phase === "focus" ? PROJECT_ID : null,
    plannedSeconds,
  };
}

function play(events: TimerEvent[], from: TimerState = initialTimerState(T0)) {
  let state = from;
  const sessions = [];
  for (const event of events) {
    const result = reduce(state, event);
    state = result.state;
    if (result.session) sessions.push(result.session);
  }
  return { state, sessions };
}

describe("transitions", () => {
  it("idle + start -> running, no session", () => {
    const result = reduce(initialTimerState(T0), startEvent());
    expect(result.session).toBeUndefined();
    expect(result.state).toEqual({
      status: "running",
      run: {
        id: RUN_ID,
        phase: "focus",
        projectId: PROJECT_ID,
        startedAt: T0,
        plannedSeconds: 1500,
        accumulatedSeconds: 0,
        description: null,
        completedFocusCount: 0,
      },
      resumedAt: T0,
      updatedAt: T0,
    });
  });

  it("running + pause -> paused with the elapsed time accumulated", () => {
    const { state, sessions } = play([startEvent(), { type: "pause", at: s(100) }]);
    expect(sessions).toEqual([]);
    expect(state.status).toBe("paused");
    expect(state.status === "paused" && state.run.accumulatedSeconds).toBe(100);
    expect(state.updatedAt).toBe(s(100));
  });

  it("paused + resume -> running from the resume instant", () => {
    const { state, sessions } = play([
      startEvent(),
      { type: "pause", at: s(100) },
      { type: "resume", at: s(400) },
    ]);
    expect(sessions).toEqual([]);
    expect(state).toMatchObject({ status: "running", resumedAt: s(400), updatedAt: s(400) });
  });

  it("running + tick before the end stays running", () => {
    const running = play([startEvent()]).state;
    expect(reduce(running, { type: "tick", at: s(1499) })).toEqual({ state: running });
  });

  it("running + tick at or past the end -> finished with a completed focus session", () => {
    const { state, sessions } = play([
      startEvent(),
      { type: "pause", at: s(100) },
      { type: "resume", at: s(400) },
      { type: "tick", at: s(5000) },
    ]);
    const endedAt = s(400 + 1400);
    expect(state).toMatchObject({ status: "finished", endedAt, updatedAt: s(5000) });
    expect(sessions).toEqual([
      {
        id: RUN_ID,
        projectId: PROJECT_ID,
        startedAt: T0,
        endedAt,
        plannedSeconds: 1500,
        focusedSeconds: 1500,
        status: "completed",
        description: null,
      },
    ]);
  });

  it("a finished break produces no session", () => {
    const { state, sessions } = play([startEvent("short_break", 300), { type: "tick", at: s(300) }]);
    expect(state.status).toBe("finished");
    expect(sessions).toEqual([]);
  });

  it("running + stop -> idle with an abandoned session of the focused time", () => {
    const { state, sessions } = play([startEvent(), { type: "stop", at: s(90.7) }]);
    expect(state).toEqual({
      status: "idle",
      completedFocusCount: 0,
      lastPhase: "focus",
      updatedAt: s(90.7),
    });
    expect(sessions).toEqual([
      {
        id: RUN_ID,
        projectId: PROJECT_ID,
        startedAt: T0,
        endedAt: s(90.7),
        plannedSeconds: 1500,
        focusedSeconds: 90,
        status: "abandoned",
        description: null,
      },
    ]);
  });

  it("paused + stop -> idle, paused time not counted", () => {
    const { state, sessions } = play([
      startEvent(),
      { type: "pause", at: s(120) },
      { type: "stop", at: s(900) },
    ]);
    expect(state.status).toBe("idle");
    expect(sessions).toMatchObject([{ status: "abandoned", focusedSeconds: 120, endedAt: s(900) }]);
  });

  it("stopping a focus run before 60 focused seconds records nothing", () => {
    expect(play([startEvent(), { type: "stop", at: s(59.9) }]).sessions).toEqual([]);
    expect(play([startEvent(), { type: "stop", at: s(60) }]).sessions).toHaveLength(1);
  });

  it("stopping a break records nothing", () => {
    const { state, sessions } = play([startEvent("long_break", 900), { type: "stop", at: s(600) }]);
    expect(state.status).toBe("idle");
    expect(sessions).toEqual([]);
  });

  it("finished + acknowledge -> idle, counting the completed focus", () => {
    const { state, sessions } = play([
      startEvent(),
      { type: "tick", at: s(1500) },
      { type: "acknowledge", at: s(1600) },
    ]);
    expect(sessions).toHaveLength(1);
    expect(state).toEqual({
      status: "idle",
      completedFocusCount: 1,
      lastPhase: "focus",
      updatedAt: s(1600),
    });
  });

  it("describe sets the note on a running or paused run", () => {
    const running = play([startEvent(), { type: "describe", at: s(10), text: "draft intro" }]).state;
    expect(running).toMatchObject({ status: "running", run: { description: "draft intro" }, updatedAt: s(10) });
    const paused = play([{ type: "pause", at: s(20) }, { type: "describe", at: s(30), text: null }], running).state;
    expect(paused).toMatchObject({ status: "paused", run: { description: null }, updatedAt: s(30) });
  });

  it("describe on a finished focus re-emits the same session with the note", () => {
    const finished = play([startEvent(), { type: "tick", at: s(1500) }]);
    const described = reduce(finished.state, { type: "describe", at: s(1510), text: "wrote tests" });
    expect(described.session).toEqual({ ...finished.sessions[0], description: "wrote tests" });
    expect(described.state).toMatchObject({ status: "finished", updatedAt: s(1510) });
  });

  const noOps: [string, TimerEvent[], TimerEvent][] = [
    ["idle + pause", [], { type: "pause", at: s(1) }],
    ["idle + resume", [], { type: "resume", at: s(1) }],
    ["idle + tick", [], { type: "tick", at: s(1) }],
    ["idle + stop", [], { type: "stop", at: s(1) }],
    ["idle + acknowledge", [], { type: "acknowledge", at: s(1) }],
    ["idle + describe", [], { type: "describe", at: s(1), text: "x" }],
    ["running + start", [startEvent()], startEvent("focus", 60, s(1))],
    ["running + resume", [startEvent()], { type: "resume", at: s(1) }],
    ["running + acknowledge", [startEvent()], { type: "acknowledge", at: s(1) }],
    ["paused + pause", [startEvent(), { type: "pause", at: s(1) }], { type: "pause", at: s(2) }],
    ["paused + tick", [startEvent(), { type: "pause", at: s(1) }], { type: "tick", at: s(9999) }],
    ["paused + start", [startEvent(), { type: "pause", at: s(1) }], startEvent("focus", 60, s(2))],
    ["finished + tick", [startEvent(), { type: "tick", at: s(1500) }], { type: "tick", at: s(1600) }],
    ["finished + stop", [startEvent(), { type: "tick", at: s(1500) }], { type: "stop", at: s(1600) }],
    ["finished + start", [startEvent(), { type: "tick", at: s(1500) }], startEvent("focus", 60, s(1600))],
  ];
  it.each(noOps)("%s is a no-op", (_, setup, event) => {
    const before = play(setup).state;
    expect(reduce(before, event)).toEqual({ state: before });
  });

  it("rejects a focus start without a project", () => {
    const idle = initialTimerState(T0);
    const event = { ...startEvent(), projectId: null };
    expect(reduce(idle, event)).toEqual({ state: idle });
  });
});

describe("elapsed and remaining", () => {
  it("excludes paused time across several pauses", () => {
    const { state } = play([
      startEvent(),
      { type: "pause", at: s(100) },
      { type: "resume", at: s(200) },
      { type: "pause", at: s(250.5) },
      { type: "resume", at: s(1000) },
    ]);
    expect(elapsedSeconds(state, s(1010))).toBe(160.5);
    expect(remainingSeconds(state, s(1010))).toBe(1339.5);
  });

  it("is derived from the clock, so a state restored later is still correct", () => {
    const running = JSON.parse(JSON.stringify(play([startEvent()]).state)) as TimerState;
    expect(remainingSeconds(running, s(600))).toBe(900);
  });

  it("never exceeds the planned duration", () => {
    const { state } = play([startEvent()]);
    expect(elapsedSeconds(state, s(99999))).toBe(1500);
    expect(remainingSeconds(state, s(99999))).toBe(0);
  });

  it("is zero when idle", () => {
    expect(elapsedSeconds(initialTimerState(T0), s(10))).toBe(0);
  });
});

describe("cycle", () => {
  const settings = { longBreakEvery: 4 };

  function completeRun(state: TimerState, phase: Phase, at: number): TimerState {
    return play(
      [
        startEvent(phase, 60, at),
        { type: "tick", at: at + 60_000 },
        { type: "acknowledge", at: at + 61_000 },
      ],
      state,
    ).state;
  }

  it("suggests focus first, then short breaks, then a long break after every 4th focus", () => {
    let state = initialTimerState(T0);
    const suggested: Phase[] = [];
    for (let i = 0; i < 10; i++) {
      if (state.status !== "idle") throw new Error("expected idle");
      const phase = nextPhase(state, settings);
      suggested.push(phase);
      state = completeRun(state, phase, s(i * 100));
    }
    expect(suggested).toEqual([
      "focus",
      "short_break",
      "focus",
      "short_break",
      "focus",
      "short_break",
      "focus",
      "long_break",
      "focus",
      "short_break",
    ]);
  });

  it("an abandoned focus does not count toward the long break", () => {
    let state = initialTimerState(T0);
    for (let i = 0; i < 3; i++) {
      state = completeRun(state, "focus", s(i * 1000));
      state = completeRun(state, "short_break", s(i * 1000 + 500));
    }
    state = play([startEvent("focus", 1500, s(9000)), { type: "stop", at: s(9100) }], state).state;
    if (state.status !== "idle") throw new Error("expected idle");
    expect(nextPhase(state, settings)).toBe("short_break");
  });

  it("suggests focus after a skipped break", () => {
    const state = play([startEvent("short_break", 300), { type: "stop", at: s(10) }]).state;
    if (state.status !== "idle") throw new Error("expected idle");
    expect(nextPhase(state, settings)).toBe("focus");
  });
});
