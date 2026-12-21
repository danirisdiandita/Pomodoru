import { describe, expect, it } from "vitest";
import { formatCountdown, formatDate, formatMinutes } from "./format";

describe("format", () => {
  it("counts down in whole seconds, rounding up", () => {
    expect(formatCountdown(1500)).toBe("25:00");
    expect(formatCountdown(0.2)).toBe("00:01");
    expect(formatCountdown(-3)).toBe("00:00");
    expect(formatCountdown(3725)).toBe("1:02:05");
  });

  it("formats minutes as hours and minutes", () => {
    expect(formatMinutes(125)).toBe("2h 5m");
    expect(formatMinutes(45)).toBe("45m");
  });

  it("formats a calendar day", () => {
    expect(formatDate("2026-03-04")).toBe("Mar 4, 2026");
  });
});
