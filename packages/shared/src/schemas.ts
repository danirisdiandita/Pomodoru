import { z } from "zod";
import { isValidTimeZone } from "./dates";

export const Id = z.uuid();
export const EpochMs = z.number().int().nonnegative();
export const LocalDate = z.iso.date();
export const TimeZone = z.string().refine(isValidTimeZone, "unknown IANA time zone");
export const Weekday = z.number().int().min(0).max(6);

export const User = z.object({
  id: z.string().min(1),
  email: z.string(),
  name: z.string().nullable(),
  timeZone: TimeZone,
  focusMinutes: z.number().int().min(1).max(180),
  shortBreakMinutes: z.number().int().min(1).max(60),
  longBreakMinutes: z.number().int().min(1).max(120),
  longBreakEvery: z.number().int().min(1).max(12),
});
export type User = z.infer<typeof User>;

export const UserPatch = User.pick({
  timeZone: true,
  focusMinutes: true,
  shortBreakMinutes: true,
  longBreakMinutes: true,
  longBreakEvery: true,
}).partial();
export type UserPatch = z.infer<typeof UserPatch>;

export type TimerSettings = Pick<User, "longBreakEvery">;

export const ProjectInput = z.object({
  name: z.string().trim().min(1).max(80),
  description: z.string().max(2000).default(""),
  targetMinutes: z.number().int().min(0).max(1440).default(120),
  weekdays: z
    .array(Weekday)
    .min(1)
    .max(7)
    .refine((days) => new Set(days).size === days.length, "weekdays must be unique")
    .default([1, 2, 3, 4, 5]),
});
export type ProjectInput = z.infer<typeof ProjectInput>;

export const Project = z.object({
  id: Id,
  name: z.string(),
  description: z.string(),
  targetMinutes: z.number().int().nonnegative(),
  weekdays: z.array(Weekday),
  archivedAt: EpochMs.nullable(),
  createdAt: EpochMs,
  updatedAt: EpochMs,
});
export type Project = z.infer<typeof Project>;

export const SessionStatus = z.enum(["completed", "abandoned"]);
export type SessionStatus = z.infer<typeof SessionStatus>;

export const SessionDescription = z.string().max(500).nullable();

export const FocusSessionInput = z
  .object({
    id: Id,
    projectId: Id,
    startedAt: EpochMs,
    endedAt: EpochMs,
    plannedSeconds: z.number().int().positive(),
    focusedSeconds: z.number().int().nonnegative(),
    status: SessionStatus,
    description: SessionDescription,
  })
  .refine((s) => s.focusedSeconds <= s.plannedSeconds, {
    message: "focusedSeconds exceeds plannedSeconds",
    path: ["focusedSeconds"],
  })
  .refine((s) => s.endedAt >= s.startedAt, {
    message: "endedAt is before startedAt",
    path: ["endedAt"],
  });
export type FocusSessionInput = z.infer<typeof FocusSessionInput>;

export const FocusSession = FocusSessionInput.safeExtend({ localDate: LocalDate });
export type FocusSession = z.infer<typeof FocusSession>;

export const Phase = z.enum(["focus", "short_break", "long_break"]);
export type Phase = z.infer<typeof Phase>;

export const Run = z.object({
  id: Id,
  phase: Phase,
  projectId: Id.nullable(),
  startedAt: EpochMs,
  plannedSeconds: z.number().int().positive(),
  // Fractional: flooring on every pause would lose up to a second per pause.
  accumulatedSeconds: z.number().nonnegative(),
  description: SessionDescription,
  completedFocusCount: z.number().int().nonnegative(),
});
export type Run = z.infer<typeof Run>;

export const TimerState = z.discriminatedUnion("status", [
  z.object({
    status: z.literal("idle"),
    completedFocusCount: z.number().int().nonnegative(),
    lastPhase: Phase.nullable(),
    updatedAt: EpochMs,
  }),
  z.object({ status: z.literal("running"), run: Run, resumedAt: EpochMs, updatedAt: EpochMs }),
  z.object({ status: z.literal("paused"), run: Run, updatedAt: EpochMs }),
  z.object({ status: z.literal("finished"), run: Run, endedAt: EpochMs, updatedAt: EpochMs }),
]);
export type TimerState = z.infer<typeof TimerState>;

export const StatsDay = z.object({
  date: LocalDate,
  minutes: z.number().int().nonnegative(),
  target: z.number().int().nonnegative(),
  level: z.union([z.literal(0), z.literal(1), z.literal(2), z.literal(3), z.literal(4)]),
});
export type StatsDay = z.infer<typeof StatsDay>;

export const Stats = z.object({
  year: z.number().int(),
  days: z.array(StatsDay),
  totalMinutes: z.number().int().nonnegative(),
  currentStreak: z.number().int().nonnegative(),
  longestStreak: z.number().int().nonnegative(),
  month: z.object({
    hitDays: z.number().int().nonnegative(),
    scheduledDays: z.number().int().nonnegative(),
  }),
});
export type Stats = z.infer<typeof Stats>;

const QueryInt = z.coerce.number().int();

export const ErrorResponse = z.object({ error: z.string() });
export type ErrorResponse = z.infer<typeof ErrorResponse>;

export const AuthRedirect = z
  .string()
  .refine(
    (uri) => uri.startsWith("pomodoru://") || uri.startsWith("http://127.0.0.1:"),
    "redirect must start with pomodoru:// or http://127.0.0.1:",
  );

export const AuthLoginQuery = z.object({ redirect: AuthRedirect });
export type AuthLoginQuery = z.infer<typeof AuthLoginQuery>;

export const AuthDevForm = z.object({ email: z.email(), redirect: AuthRedirect });
export type AuthDevForm = z.infer<typeof AuthDevForm>;

export const ProjectsListQuery = z.object({
  includeArchived: z
    .enum(["0", "1"])
    .optional()
    .transform((flag) => flag === "1"),
});
export type ProjectsListQuery = z.infer<typeof ProjectsListQuery>;

export const SessionsListQuery = z.object({
  projectId: Id.optional(),
  before: QueryInt.pipe(EpochMs).optional(),
  limit: QueryInt.min(1).max(100).default(30),
});
export type SessionsListQuery = z.infer<typeof SessionsListQuery>;

export const SessionsListResponse = z.object({
  items: z.array(FocusSession),
  nextBefore: EpochMs.nullable(),
});
export type SessionsListResponse = z.infer<typeof SessionsListResponse>;

export const SessionsSyncBody = z.object({ sessions: z.array(FocusSessionInput).max(200) });
export type SessionsSyncBody = z.infer<typeof SessionsSyncBody>;

export const SessionsSyncResponse = z.object({ syncedIds: z.array(Id) });
export type SessionsSyncResponse = z.infer<typeof SessionsSyncResponse>;

export const SessionPatch = z.object({ description: SessionDescription });
export type SessionPatch = z.infer<typeof SessionPatch>;

export const TimerPutBody = z.object({ state: TimerState });
export type TimerPutBody = z.infer<typeof TimerPutBody>;

export const TimerResponse = z.object({ state: TimerState.nullable() });
export type TimerResponse = z.infer<typeof TimerResponse>;

export const StatsQuery = z.object({
  year: QueryInt.min(1970).max(9999),
  projectId: Id.optional(),
});
export type StatsQuery = z.infer<typeof StatsQuery>;
