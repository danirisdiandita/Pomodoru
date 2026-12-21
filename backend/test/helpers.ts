import { env } from "cloudflare:workers";
import app from "../src/index";

export type TestEnv = typeof env;

export function request(path: string, init: RequestInit = {}, bindings: TestEnv = env) {
  return app.request(path, init, bindings);
}

export function api(token: string, path: string, init: RequestInit & { json?: unknown } = {}) {
  const { json, ...rest } = init;
  const headers = new Headers(rest.headers);
  headers.set("cf-access-token", token);
  if (json !== undefined) headers.set("content-type", "application/json");
  return request(`/api${path}`, {
    ...rest,
    headers,
    body: json === undefined ? rest.body : JSON.stringify(json),
  });
}

export async function devLogin(email = `${crypto.randomUUID()}@example.com`) {
  const res = await request("/auth/dev", {
    method: "POST",
    body: new URLSearchParams({ email, redirect: "pomodoru://auth" }),
  });
  const location = new URL(res.headers.get("location")!);
  return { email, token: location.searchParams.get("token")! };
}

export function projectBody(overrides: Record<string, unknown> = {}) {
  return { name: "Writing", description: "", targetMinutes: 120, weekdays: [1, 2, 3, 4, 5], ...overrides };
}

export function sessionBody(projectId: string, overrides: Record<string, unknown> = {}) {
  const startedAt = Date.UTC(2026, 2, 10, 9, 0, 0);
  return {
    id: crypto.randomUUID(),
    projectId,
    startedAt,
    endedAt: startedAt + 25 * 60_000,
    plannedSeconds: 1500,
    focusedSeconds: 1500,
    status: "completed",
    description: null,
    ...overrides,
  };
}

export async function createProject(token: string, overrides: Record<string, unknown> = {}) {
  const id = crypto.randomUUID();
  const res = await api(token, `/projects/${id}`, { method: "PUT", json: projectBody(overrides) });
  if (res.status !== 200) throw new Error(`createProject: ${res.status} ${await res.text()}`);
  return id;
}
