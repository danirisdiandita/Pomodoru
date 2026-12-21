import { eachDay, weekday, type StatsDay } from "@pomodoru/shared";
import { monthLabel } from "./format";

/** `day` is null for a day of the year that hasn't happened yet. */
export type HeatmapCell = { date: string; day: StatsDay | null };

export type HeatmapGrid = {
  /** Columns are weeks starting on Sunday; each holds 7 rows, null outside the year. */
  weeks: (HeatmapCell | null)[][];
  /** The week column where each month's first day falls. */
  months: { label: string; week: number }[];
};

export function heatmapGrid(year: number, days: readonly StatsDay[]): HeatmapGrid {
  const byDate = new Map(days.map((day) => [day.date, day]));
  const first = `${year}-01-01`;
  const lead = weekday(first);
  const weeks: (HeatmapCell | null)[][] = [];
  const months: HeatmapGrid["months"] = [];

  eachDay(first, `${year}-12-31`).forEach((date, index) => {
    const slot = lead + index;
    const week = Math.floor(slot / 7);
    const column = (weeks[week] ??= Array.from({ length: 7 }, () => null));
    column[slot % 7] = { date, day: byDate.get(date) ?? null };
    if (date.endsWith("-01")) months.push({ label: monthLabel(Number(date.slice(5, 7)) - 1), week });
  });

  return { weeks, months };
}

