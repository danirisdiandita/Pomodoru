import type { StatsDay } from "@pomodoru/shared";
import { describe, expect, it } from "vitest";
import { heatmapGrid } from "./heatmap";

const day = (date: string, minutes: number): StatsDay => ({ date, minutes, target: 120, level: 1 });

describe("heatmapGrid", () => {
  it("places Jan 1 on its weekday row and pads the first week", () => {
    // 2026-01-01 is a Thursday.
    const { weeks } = heatmapGrid(2026, []);
    expect(weeks[0]!.slice(0, 4)).toEqual([null, null, null, null]);
    expect(weeks[0]![4]?.date).toBe("2026-01-01");
  });

  it("lays out a full year as 53 Sunday-first weeks of 7 rows", () => {
    const { weeks } = heatmapGrid(2026, []);
    expect(weeks).toHaveLength(53);
    expect(weeks.every((week) => week.length === 7)).toBe(true);
    expect(weeks.flat().filter(Boolean)).toHaveLength(365);
    expect(weeks[52]![4]?.date).toBe("2026-12-31");
  });

  it("needs a 54th column when a leap year starts on Saturday", () => {
    expect(heatmapGrid(2028, []).weeks).toHaveLength(54);
  });

  it("attaches stats to their day and leaves future days empty", () => {
    const { weeks } = heatmapGrid(2026, [day("2026-01-02", 30)]);
    expect(weeks[0]![5]?.day?.minutes).toBe(30);
    expect(weeks[0]![6]).toEqual({ date: "2026-01-03", day: null });
  });

  it("labels each month at the week holding its first day", () => {
    const { months } = heatmapGrid(2026, []);
    expect(months).toHaveLength(12);
    expect(months[0]).toEqual({ label: "Jan", week: 0 });
    // 2026-02-01 is a Sunday: slot 4 + 31 = 35, week 5.
    expect(months[1]).toEqual({ label: "Feb", week: 5 });
  });
});
