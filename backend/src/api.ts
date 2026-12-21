import {
  computeStats,
  Id,
  localDate,
  ProjectInput,
  ProjectsListQuery,
  SessionPatch,
  SessionsListQuery,
  SessionsSyncBody,
  StatsQuery,
  TimerPutBody,
  UserPatch,
  type FocusSession,
  type Project,
  type User,
} from "@pomodoru/shared";
import { and, asc, desc, eq, inArray, isNull, lt, sql, sum } from "drizzle-orm";
import { drizzle, type DrizzleD1Database } from "drizzle-orm/d1";
import { Hono } from "hono";
import { z } from "zod";
import { tokenFrom, verifierFor } from "./auth";
import { activeTimers, focusSessions, projects, users } from "./db/schema";
import type { Bindings } from "./env";
import { parse } from "./validate";

type Env = { Bindings: Bindings; Variables: { db: DrizzleD1Database; user: User } };

const IdParam = z.object({ id: Id });

function toUser(row: typeof users.$inferSelect): User {
  const { createdAt: _createdAt, ...user } = row;
  return user;
}

function toProject(row: typeof projects.$inferSelect): Project {
  const { userId: _userId, ...project } = row;
  return project;
}

function toSession(row: typeof focusSessions.$inferSelect): FocusSession {
  const { userId: _userId, ...session } = row;
  return session;
}

async function findOrCreateUser(db: DrizzleD1Database, sub: string, email: string) {
  const existing = await db.select().from(users).where(eq(users.id, sub)).get();
  if (existing) return existing;
  await db.insert(users).values({ id: sub, email, createdAt: Date.now() }).onConflictDoNothing();
  return db.select().from(users).where(eq(users.id, sub)).get();
}

export const apiRoutes = new Hono<Env>()
  .use(async (c, next) => {
    const token = tokenFrom(c.req.raw.headers);
    const identity = token ? await verifierFor(c.env).verify(token) : null;
    if (!identity) return c.json({ error: "missing or invalid token" }, 401);
    const db = drizzle(c.env.DB);
    const user = await findOrCreateUser(db, identity.sub, identity.email);
    if (!user) throw new Error(`user ${identity.sub} vanished after upsert`);
    c.set("db", db);
    c.set("user", toUser(user));
    await next();
  })

  .get("/me", (c) => c.json(c.get("user")))
  .patch("/me", parse("json", UserPatch), async (c) => {
    const patch = c.req.valid("json");
    const { id } = c.get("user");
    const db = c.get("db");
    const row =
      Object.keys(patch).length === 0
        ? await db.select().from(users).where(eq(users.id, id)).get()
        : await db.update(users).set(patch).where(eq(users.id, id)).returning().get();
    return c.json(toUser(row!));
  })

  .get("/projects", parse("query", ProjectsListQuery), async (c) => {
    const { includeArchived } = c.req.valid("query");
    const userId = c.get("user").id;
    const rows = await c
      .get("db")
      .select()
      .from(projects)
      .where(
        and(eq(projects.userId, userId), includeArchived ? undefined : isNull(projects.archivedAt)),
      )
      .orderBy(asc(projects.createdAt), asc(projects.id));
    return c.json(rows.map(toProject));
  })
  .put("/projects/:id", parse("param", IdParam), parse("json", ProjectInput), async (c) => {
    const { id } = c.req.valid("param");
    const input = c.req.valid("json");
    const userId = c.get("user").id;
    const now = Date.now();
    const row = await c
      .get("db")
      .insert(projects)
      .values({ id, userId, ...input, archivedAt: null, createdAt: now, updatedAt: now })
      .onConflictDoUpdate({
        target: projects.id,
        set: { ...input, updatedAt: now },
        setWhere: eq(projects.userId, userId),
      })
      .returning()
      .get();
    if (!row) return c.json({ error: "project id belongs to another user" }, 409);
    return c.json(toProject(row));
  })
  .delete("/projects/:id", parse("param", IdParam), async (c) => {
    const { id } = c.req.valid("param");
    const row = await c
      .get("db")
      .update(projects)
      .set({ archivedAt: sql`coalesce(${projects.archivedAt}, ${Date.now()})` })
      .where(and(eq(projects.id, id), eq(projects.userId, c.get("user").id)))
      .returning()
      .get();
    if (!row) return c.json({ error: "project not found" }, 404);
    return c.json(toProject(row));
  })

  .get("/sessions", parse("query", SessionsListQuery), async (c) => {
    const { projectId, before, limit } = c.req.valid("query");
    const rows = await c
      .get("db")
      .select()
      .from(focusSessions)
      .where(
        and(
          eq(focusSessions.userId, c.get("user").id),
          projectId === undefined ? undefined : eq(focusSessions.projectId, projectId),
          before === undefined ? undefined : lt(focusSessions.startedAt, before),
        ),
      )
      .orderBy(desc(focusSessions.startedAt), desc(focusSessions.id))
      .limit(limit + 1);
    const items = rows.slice(0, limit).map(toSession);
    const nextBefore = rows.length > limit ? items[items.length - 1]!.startedAt : null;
    return c.json({ items, nextBefore });
  })
  .post("/sessions/sync", parse("json", SessionsSyncBody), async (c) => {
    const { sessions } = c.req.valid("json");
    const user = c.get("user");
    const db = c.get("db");
    if (sessions.length === 0) return c.json({ syncedIds: [] });

    const projectIds = [...new Set(sessions.map((s) => s.projectId))];
    const owned = new Set(
      (
        await db
          .select({ id: projects.id })
          .from(projects)
          .where(and(eq(projects.userId, user.id), inArray(projects.id, projectIds)))
      ).map((p) => p.id),
    );
    const accepted = sessions.filter((s) => owned.has(s.projectId));
    if (accepted.length === 0) return c.json({ syncedIds: [] });

    // One statement per session: D1 caps bound parameters per statement, and batch() runs them in one transaction.
    const statements = accepted.map((session) => {
      const { id: _id, ...fields } = session;
      return db
        .insert(focusSessions)
        .values({
          ...session,
          userId: user.id,
          localDate: localDate(session.startedAt, user.timeZone),
        })
        .onConflictDoUpdate({
          target: focusSessions.id,
          set: fields,
          setWhere: eq(focusSessions.userId, user.id),
        })
        .returning({ id: focusSessions.id });
    });
    const results = await db.batch(statements as [(typeof statements)[number]]);
    return c.json({ syncedIds: results.flat().map((r) => r.id) });
  })
  .patch("/sessions/:id", parse("param", IdParam), parse("json", SessionPatch), async (c) => {
    const { id } = c.req.valid("param");
    const { description } = c.req.valid("json");
    const row = await c
      .get("db")
      .update(focusSessions)
      .set({ description })
      .where(and(eq(focusSessions.id, id), eq(focusSessions.userId, c.get("user").id)))
      .returning()
      .get();
    if (!row) return c.json({ error: "session not found" }, 404);
    return c.json(toSession(row));
  })

  .get("/timer", async (c) => {
    const row = await c
      .get("db")
      .select({ state: activeTimers.state })
      .from(activeTimers)
      .where(eq(activeTimers.userId, c.get("user").id))
      .get();
    return c.json({ state: row?.state ?? null });
  })
  .put("/timer", parse("json", TimerPutBody), async (c) => {
    const { state } = c.req.valid("json");
    const userId = c.get("user").id;
    const db = c.get("db");
    const [, stored] = await db.batch([
      db
        .insert(activeTimers)
        .values({ userId, state, updatedAt: state.updatedAt })
        .onConflictDoUpdate({
          target: activeTimers.userId,
          set: { state, updatedAt: state.updatedAt },
          setWhere: sql`excluded.updated_at > ${activeTimers.updatedAt}`,
        }),
      db.select({ state: activeTimers.state }).from(activeTimers).where(eq(activeTimers.userId, userId)),
    ]);
    return c.json({ state: stored[0]!.state });
  })

  .get("/stats", parse("query", StatsQuery), async (c) => {
    const { year, projectId } = c.req.valid("query");
    const user = c.get("user");
    const db = c.get("db");
    const [userProjects, dailySums] = await db.batch([
      db.select().from(projects).where(eq(projects.userId, user.id)),
      db
        .select({
          localDate: focusSessions.localDate,
          projectId: focusSessions.projectId,
          focusedSeconds: sum(focusSessions.focusedSeconds).mapWith(Number),
        })
        .from(focusSessions)
        .where(eq(focusSessions.userId, user.id))
        .groupBy(focusSessions.localDate, focusSessions.projectId),
    ]);
    if (projectId !== undefined && !userProjects.some((p) => p.id === projectId)) {
      return c.json({ error: "project not found" }, 404);
    }
    return c.json(
      computeStats({
        sessions: dailySums,
        projects: userProjects,
        year,
        today: localDate(Date.now(), user.timeZone),
        projectId,
      }),
    );
  });
