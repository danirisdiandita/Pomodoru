import type { SessionStatus, TimerState } from "@pomodoru/shared";
import { index, integer, sqliteTable, text } from "drizzle-orm/sqlite-core";

export const users = sqliteTable("users", {
  id: text("id").primaryKey(),
  email: text("email").notNull(),
  name: text("name"),
  timeZone: text("time_zone").notNull().default("UTC"),
  focusMinutes: integer("focus_minutes").notNull().default(25),
  shortBreakMinutes: integer("short_break_minutes").notNull().default(5),
  longBreakMinutes: integer("long_break_minutes").notNull().default(15),
  longBreakEvery: integer("long_break_every").notNull().default(4),
  createdAt: integer("created_at").notNull(),
});

export const projects = sqliteTable(
  "projects",
  {
    id: text("id").primaryKey(),
    userId: text("user_id")
      .notNull()
      .references(() => users.id),
    name: text("name").notNull(),
    description: text("description").notNull(),
    targetMinutes: integer("target_minutes").notNull(),
    weekdays: text("weekdays", { mode: "json" }).notNull().$type<number[]>(),
    archivedAt: integer("archived_at"),
    createdAt: integer("created_at").notNull(),
    updatedAt: integer("updated_at").notNull(),
  },
  (t) => [index("projects_user_idx").on(t.userId, t.createdAt)],
);

export const focusSessions = sqliteTable(
  "focus_sessions",
  {
    id: text("id").primaryKey(),
    userId: text("user_id")
      .notNull()
      .references(() => users.id),
    projectId: text("project_id")
      .notNull()
      .references(() => projects.id),
    startedAt: integer("started_at").notNull(),
    endedAt: integer("ended_at").notNull(),
    plannedSeconds: integer("planned_seconds").notNull(),
    focusedSeconds: integer("focused_seconds").notNull(),
    status: text("status").notNull().$type<SessionStatus>(),
    description: text("description"),
    localDate: text("local_date").notNull(),
  },
  (t) => [
    index("focus_sessions_user_date_idx").on(t.userId, t.localDate),
    index("focus_sessions_user_started_idx").on(t.userId, t.startedAt),
  ],
);

export const activeTimers = sqliteTable("active_timers", {
  userId: text("user_id")
    .primaryKey()
    .references(() => users.id),
  state: text("state", { mode: "json" }).notNull().$type<TimerState>(),
  updatedAt: integer("updated_at").notNull(),
});
