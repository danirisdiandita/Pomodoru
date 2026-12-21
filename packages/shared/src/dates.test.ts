import { describe, expect, it } from "vitest";
import { addDays, eachDay, isValidTimeZone, localDate, weekday } from "./dates";

describe("localDate", () => {
  it("puts 23:30 UTC on the next day in Asia/Jakarta", () => {
    const instant = Date.UTC(2026, 11, 20, 23, 30);
    expect(localDate(instant, "UTC")).toBe("2026-12-20");
    expect(localDate(instant, "Asia/Jakarta")).toBe("2026-12-21");
  });

  it("puts 03:00 UTC on the previous day in America/Los_Angeles", () => {
    expect(localDate(Date.UTC(2026, 0, 1, 3), "America/Los_Angeles")).toBe("2025-12-31");
  });
});

describe("calendar helpers", () => {
  it("knows weekdays with 0 as Sunday", () => {
    expect(weekday("2026-12-20")).toBe(0);
    expect(weekday("2026-12-21")).toBe(1);
    expect(weekday("2026-12-19")).toBe(6);
  });

  it("adds days across month and leap-year boundaries", () => {
    expect(addDays("2024-02-28", 1)).toBe("2024-02-29");
    expect(addDays("2026-12-31", 1)).toBe("2027-01-01");
    expect(addDays("2026-03-01", -1)).toBe("2026-02-28");
  });

  it("iterates inclusive ranges", () => {
    expect(eachDay("2026-12-30", "2027-01-02")).toEqual(["2026-12-30", "2026-12-31", "2027-01-01", "2027-01-02"]);
    expect(eachDay("2026-12-02", "2026-12-01")).toEqual([]);
  });

  it("validates IANA time zones", () => {
    expect(isValidTimeZone("Asia/Jakarta")).toBe(true);
    expect(isValidTimeZone("Mars/Olympus")).toBe(false);
  });
});
