import { describe, expect, it } from "vitest";
import { computeStats, type StatsProject, type StatsSession } from "./stats";

const C = "cccccccc-cccc-4ccc-8ccc-cccccccccccc";
const A = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const B = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

const weekdaysProject = (id: string, targetMinutes: number, archivedAt: number | null = null): StatsProject => ({
  id,
  targetMinutes,
  weekdays: [1, 2, 3, 4, 5],
  archivedAt,
});

const minutes = (localDate: string, mins: number, projectId = A): StatsSession => ({
  localDate,
  focusedSeconds: mins * 60,
  projectId,
});

// 2026-12-14 is a Monday; 2026-12-19/20 are Saturday/Sunday; 2026-12-21 is a Monday.
const TODAY = "2026-12-21";

function stats(sessions: StatsSession[], projects: StatsProject[], extra: { projectId?: string; today?: string; year?: number } = {}) {
  return computeStats({ sessions, projects, year: extra.year ?? 2026, today: extra.today ?? TODAY, projectId: extra.projectId });
}

const dayOf = (result: ReturnType<typeof computeStats>, date: string) => result.days.find((d) => d.date === date);

describe("days", () => {
  it("lists every day of the year up to today", () => {
    const result = stats([], [weekdaysProject(A, 120)]);
    expect(result.days).toHaveLength(355);
    expect(result.days[0]?.date).toBe("2026-01-01");
    expect(result.days.at(-1)?.date).toBe(TODAY);
  });

  it("lists the whole year for a past year", () => {
    expect(stats([], [], { year: 2024 }).days).toHaveLength(366);
  });

  it("floors minutes after summing a day's sessions", () => {
    const sessions = [
      { localDate: "2026-12-14", focusedSeconds: 90, projectId: A },
      { localDate: "2026-12-14", focusedSeconds: 90, projectId: A },
    ];
    expect(dayOf(stats(sessions, [weekdaysProject(A, 120)]), "2026-12-14")?.minutes).toBe(3);
  });

  it("gives target only on the project's weekdays", () => {
    const result = stats([], [weekdaysProject(A, 120)]);
    expect(dayOf(result, "2026-12-18")?.target).toBe(120);
    expect(dayOf(result, "2026-12-19")?.target).toBe(0);
  });

  it("sums targets of non-archived projects overall, excluding archived ones", () => {
    const projects = [weekdaysProject(A, 120), weekdaysProject(B, 60), weekdaysProject(C, 999, 1_700_000_000_000)];
    expect(dayOf(stats([], projects), "2026-12-14")?.target).toBe(180);
  });

  it("filters to one project when projectId is given", () => {
    const projects = [weekdaysProject(A, 120), weekdaysProject(B, 60)];
    const sessions = [minutes("2026-12-14", 30, A), minutes("2026-12-14", 45, B)];
    const day = dayOf(stats(sessions, projects, { projectId: B }), "2026-12-14");
    expect(day).toEqual({ date: "2026-12-14", minutes: 45, target: 60, level: 3 });
  });

  it("totals the year's minutes", () => {
    const sessions = [minutes("2025-12-31", 500), minutes("2026-01-02", 30), minutes("2026-12-14", 45)];
    expect(stats(sessions, [weekdaysProject(A, 120)]).totalMinutes).toBe(75);
  });
});

describe("level", () => {
  const cases: [number, number, number][] = [
    [0, 120, 0],
    [29, 120, 0],
    [30, 120, 1],
    [59, 120, 1],
    [60, 120, 2],
    [90, 120, 3],
    [119, 120, 3],
    [120, 120, 4],
    [500, 120, 4],
    [0, 0, 0],
    [1, 0, 1],
  ];
  it.each(cases)("%i minutes against target %i is level %i", (mins, target, level) => {
    const result = stats(mins ? [minutes("2026-12-14", mins)] : [], [weekdaysProject(A, target)]);
    expect(dayOf(result, "2026-12-14")?.level).toBe(level);
  });
});

describe("streaks", () => {
  const projects = [weekdaysProject(A, 60)];

  it("counts scheduled days across an unscheduled weekend", () => {
    const sessions = ["2026-12-17", "2026-12-18", "2026-12-21"].map((d) => minutes(d, 60));
    const result = stats(sessions, projects);
    expect(result.currentStreak).toBe(3);
    expect(result.longestStreak).toBe(3);
  });

  it("does not break the current streak on a today not yet hit", () => {
    const sessions = ["2026-12-16", "2026-12-17", "2026-12-18", "2026-12-21"].map((d) => minutes(d, d === TODAY ? 10 : 60));
    expect(stats(sessions, projects).currentStreak).toBe(3);
  });

  it("is broken by a missed scheduled day", () => {
    const sessions = ["2026-12-14", "2026-12-15", "2026-12-17", "2026-12-18"].map((d) => minutes(d, 60));
    const result = stats(sessions, projects);
    expect(result.currentStreak).toBe(2);
    expect(result.longestStreak).toBe(2);
  });

  it("is zero when the last scheduled day before today was missed", () => {
    expect(stats([minutes("2026-12-17", 60)], projects).currentStreak).toBe(0);
  });

  it("finds the longest streak across years", () => {
    const sessions = ["2025-12-29", "2025-12-30", "2025-12-31", "2026-01-01", "2026-01-02", "2026-12-21"].map((d) => minutes(d, 60));
    const result = stats(sessions, projects);
    expect(result.longestStreak).toBe(5);
    expect(result.currentStreak).toBe(1);
  });
});

describe("month", () => {
  it("counts scheduled and hit days of the current month up to today", () => {
    const sessions = [minutes("2026-12-01", 60), minutes("2026-12-02", 59), minutes("2026-12-21", 60), minutes("2026-11-30", 60)];
    expect(stats(sessions, [weekdaysProject(A, 60)]).month).toEqual({ hitDays: 2, scheduledDays: 15 });
  });
});
