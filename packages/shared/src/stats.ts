import { eachDay, weekday } from "./dates";
import type { Project, Stats, StatsDay } from "./schemas";

export type StatsSession = { localDate: string; focusedSeconds: number; projectId: string };
export type StatsProject = Pick<Project, "id" | "targetMinutes" | "weekdays" | "archivedAt">;

export type StatsInput = {
  /** Every session (or per-day, per-project sums) the user has, across all years, for the streaks. */
  sessions: StatsSession[];
  projects: StatsProject[];
  year: number;
  today: string;
  projectId?: string;
};

export function computeStats({ sessions, projects, year, today, projectId }: StatsInput): Stats {
  const secondsByDate = new Map<string, number>();
  for (const session of sessions) {
    if (projectId !== undefined && session.projectId !== projectId) continue;
    if (session.localDate > today) continue;
    secondsByDate.set(
      session.localDate,
      (secondsByDate.get(session.localDate) ?? 0) + session.focusedSeconds,
    );
  }

  const counted =
    projectId === undefined
      ? projects.filter((project) => project.archivedAt === null)
      : projects.filter((project) => project.id === projectId);
  const targetByWeekday = Array.from({ length: 7 }, (_, day) =>
    counted.reduce(
      (sum, project) => sum + (project.weekdays.includes(day) ? project.targetMinutes : 0),
      0,
    ),
  );

  const dayOf = (date: string): StatsDay => {
    const minutes = Math.floor((secondsByDate.get(date) ?? 0) / 60);
    const target = targetByWeekday[weekday(date)]!;
    return { date, minutes, target, level: levelOf(minutes, target) };
  };

  const yearEnd = `${year}-12-31` < today ? `${year}-12-31` : today;
  const days = eachDay(`${year}-01-01`, yearEnd).map(dayOf);

  const firstDate = [...secondsByDate.keys()].sort()[0];
  let currentStreak = 0;
  let longestStreak = 0;
  for (const day of firstDate === undefined ? [] : eachDay(firstDate, today).map(dayOf)) {
    if (day.target === 0) continue;
    if (isHit(day)) {
      currentStreak += 1;
      longestStreak = Math.max(longestStreak, currentStreak);
    } else if (day.date !== today) {
      currentStreak = 0;
    }
  }

  const month = { hitDays: 0, scheduledDays: 0 };
  for (const day of eachDay(`${today.slice(0, 7)}-01`, today).map(dayOf)) {
    if (day.target === 0) continue;
    month.scheduledDays += 1;
    if (isHit(day)) month.hitDays += 1;
  }

  return {
    year,
    days,
    totalMinutes: days.reduce((sum, day) => sum + day.minutes, 0),
    currentStreak,
    longestStreak,
    month,
  };
}

function isHit(day: StatsDay): boolean {
  return day.target > 0 && day.minutes >= day.target;
}

function levelOf(minutes: number, target: number): StatsDay["level"] {
  if (target === 0) return minutes > 0 ? 1 : 0;
  return Math.min(4, Math.floor((minutes * 4) / target)) as StatsDay["level"];
}
