import {
  addDays,
  computeStats,
  localDate,
  weekday,
  type FocusSession,
  type Project,
  type Stats,
  type User,
} from "@pomodoru/shared";

/** Offline fixture for development without a backend: the shapes the API would return. */
export type DemoData = {
  me: User;
  projects: Project[];
  stats: { projectId: string | null; stats: Stats }[];
  sessions: FocusSession[];
};

function random(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const uuidFor = (n: number) => `00000000-0000-4000-8000-${n.toString(16).padStart(12, "0")}`;

export function buildDemoData(now: number, timeZone: string): DemoData {
  const created = now - 400 * 86_400_000;
  const project = (n: number, name: string, description: string, targetMinutes: number, weekdays: number[]): Project => ({
    id: uuidFor(n),
    name,
    description,
    targetMinutes,
    weekdays,
    archivedAt: null,
    createdAt: created,
    updatedAt: created,
  });
  const projects = [
    project(1, "Pomodoru app", "Ship the mobile and desktop clients", 120, [1, 2, 3, 4, 5]),
    project(2, "Reading", "One chapter a day", 30, [0, 1, 2, 3, 4, 5, 6]),
    project(3, "Thesis", "Write the methods section", 90, [1, 3, 5]),
  ];

  const today = localDate(now, timeZone);
  const next = random(42);
  const sessions: FocusSession[] = [];
  for (let back = 300; back >= 1; back--) {
    const date = addDays(today, -back);
    for (const p of projects) {
      if (!p.weekdays.includes(weekday(date)) || next() < 0.2) continue;
      let minutes = Math.round(p.targetMinutes * (0.3 + next() * 1.0));
      for (let slot = 0; minutes > 0; slot++) {
        const focused = Math.min(25, minutes) * 60;
        const startedAt = Date.parse(`${date}T09:00:00Z`) + slot * 30 * 60_000;
        sessions.push({
          id: uuidFor(1000 + sessions.length),
          projectId: p.id,
          startedAt,
          endedAt: startedAt + focused * 1000,
          plannedSeconds: 1500,
          focusedSeconds: focused,
          status: focused === 1500 ? "completed" : "abandoned",
          description: null,
          localDate: date,
        });
        minutes -= 25;
      }
    }
  }

  const year = Number(today.slice(0, 4));
  const stats = [null, ...projects.map((p) => p.id)].map((projectId) => ({
    projectId,
    stats: computeStats({ sessions, projects, year, today, projectId: projectId ?? undefined }),
  }));

  return {
    me: {
      id: "dev:demo@pomodoru.local",
      email: "demo@pomodoru.local",
      name: "Demo",
      timeZone,
      focusMinutes: 25,
      shortBreakMinutes: 5,
      longBreakMinutes: 15,
      longBreakEvery: 4,
    },
    projects,
    stats,
    sessions: sessions.slice(-20).reverse(),
  };
}
