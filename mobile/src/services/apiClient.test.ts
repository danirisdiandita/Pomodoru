import { afterEach, describe, expect, it, vi } from "vitest";
import { apiFetch, ApiError, type Schema } from "./apiClient";

vi.mock("@/state/stores", () => ({
  apiBaseUrl: () => "https://api.test",
  tokenStore: { get: () => "expired-token" },
}));

const Me: Schema<{ id: string }> = {
  safeParse: (data) =>
    typeof data === "object" && data !== null && typeof (data as { id?: unknown }).id === "string"
      ? { success: true, data: data as { id: string } }
      : { success: false },
};

function reply(body: string, init: ResponseInit & { redirected?: boolean } = {}) {
  const response = new Response(body, init);
  if (init.redirected) Object.defineProperty(response, "redirected", { value: true });
  vi.stubGlobal("fetch", vi.fn(async () => response));
}

async function failure(): Promise<ApiError> {
  const error = await apiFetch("/api/me", Me).catch((e: unknown) => e);
  expect(error).toBeInstanceOf(ApiError);
  return error as ApiError;
}

afterEach(() => vi.unstubAllGlobals());

describe("apiFetch", () => {
  it("parses a JSON reply", async () => {
    reply(JSON.stringify({ id: "u1" }), { headers: { "content-type": "application/json" } });
    await expect(apiFetch("/api/me", Me)).resolves.toEqual({ id: "u1" });
  });

  it("treats 401 as signed out", async () => {
    reply(JSON.stringify({ error: "bad token" }), { status: 401, headers: { "content-type": "application/json" } });
    expect((await failure()).isUnauthorized).toBe(true);
  });

  it("treats Cloudflare Access's sign-in page, reached by following its redirect, as signed out", async () => {
    reply("<!DOCTYPE html><title>Sign in ・ Cloudflare Access</title>", {
      headers: { "content-type": "text/html;charset=UTF-8" },
      redirected: true,
    });
    expect((await failure()).isUnauthorized).toBe(true);
  });

  it("treats that page as signed out even when the platform does not report the redirect", async () => {
    reply("<!DOCTYPE html><title>Sign in ・ Cloudflare Access</title>", { headers: { "content-type": "text/html" } });
    expect((await failure()).isUnauthorized).toBe(true);
  });

  it("keeps other failures distinct", async () => {
    reply(JSON.stringify({ unexpected: true }), { headers: { "content-type": "application/json" } });
    const error = await failure();
    expect(error.isUnauthorized).toBe(false);
    expect(error.kind).toBe("invalid-response");
  });
});
