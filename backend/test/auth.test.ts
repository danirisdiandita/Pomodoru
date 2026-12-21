import { env } from "cloudflare:workers";
import { exportJWK, generateKeyPair, SignJWT, type CryptoKey } from "jose";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { api, devLogin, request } from "./helpers";

describe("health", () => {
  it("answers ok", async () => {
    const res = await request("/health");
    expect(await res.json()).toEqual({ ok: true });
  });
});

describe("dev auth", () => {
  it("serves an email form that posts to /auth/dev with the redirect", async () => {
    const res = await request("/auth/login?redirect=pomodoru://auth");
    expect(res.status).toBe(200);
    const html = await res.text();
    expect(html).toContain('action="/auth/dev"');
    expect(html).toContain('value="pomodoru://auth"');
  });

  it("rejects redirects outside the allowlist", async () => {
    const res = await request("/auth/login?redirect=https://evil.example/cb");
    expect(res.status).toBe(400);
    expect(await res.json()).toEqual({ error: expect.any(String) });

    const post = await request("/auth/dev", {
      method: "POST",
      body: new URLSearchParams({ email: "a@example.com", redirect: "https://evil.example" }),
    });
    expect(post.status).toBe(400);
  });

  it("redirects to the mobile scheme exactly as <uri>?token=<jwt>", async () => {
    const res = await request("/auth/dev", {
      method: "POST",
      body: new URLSearchParams({ email: "ana@example.com", redirect: "pomodoru://auth" }),
    });
    expect(res.status).toBe(302);
    expect(res.headers.get("location")).toMatch(/^pomodoru:\/\/auth\?token=[\w.-]+$/);
  });

  it("redirects to the desktop loopback with a token that authenticates", async () => {
    const res = await request("/auth/dev", {
      method: "POST",
      body: new URLSearchParams({ email: "ana@example.com", redirect: "http://127.0.0.1:4567/callback" }),
    });
    expect(res.status).toBe(302);
    const location = new URL(res.headers.get("location")!);
    expect(`${location.origin}${location.pathname}`).toBe("http://127.0.0.1:4567/callback");

    const me = await api(location.searchParams.get("token")!, "/me");
    expect(me.status).toBe(200);
    expect(await me.json()).toEqual({
      id: "dev:ana@example.com",
      email: "ana@example.com",
      name: null,
      timeZone: "UTC",
      focusMinutes: 25,
      shortBreakMinutes: 5,
      longBreakMinutes: 15,
      longBreakEvery: 4,
    });
  });

  it("returns 401 without a token, with garbage, and with a token signed by another secret", async () => {
    const none = await request("/api/me");
    expect(none.status).toBe(401);
    expect(await none.json()).toEqual({ error: expect.any(String) });

    expect((await api("not-a-jwt", "/me")).status).toBe(401);

    const forged = await new SignJWT({ email: "x@example.com" })
      .setProtectedHeader({ alg: "HS256" })
      .setSubject("dev:x@example.com")
      .setExpirationTime("1h")
      .sign(new TextEncoder().encode("some-other-secret"));
    expect((await api(forged, "/me")).status).toBe(401);
  });

  it("rejects an expired dev token", async () => {
    const expired = await new SignJWT({ email: "x@example.com" })
      .setProtectedHeader({ alg: "HS256" })
      .setSubject("dev:x@example.com")
      .setExpirationTime(Math.floor(Date.now() / 1000) - 60)
      .sign(new TextEncoder().encode(env.DEV_JWT_SECRET!));
    expect((await api(expired, "/me")).status).toBe(401);
  });
});

describe("access auth", () => {
  const teamDomain = "pomodoru-test.cloudflareaccess.com";
  const aud = "test-aud-tag";
  const accessEnv = { ...env, AUTH_MODE: "access", ACCESS_TEAM_DOMAIN: teamDomain, ACCESS_AUD: aud };
  let privateKey: CryptoKey;
  let jwks: { keys: unknown[] };

  beforeAll(async () => {
    const pair = await generateKeyPair("RS256");
    privateKey = pair.privateKey;
    jwks = { keys: [{ ...(await exportJWK(pair.publicKey)), kid: "k1", alg: "RS256", use: "sig" }] };
  });

  function mockCerts() {
    const realFetch = globalThis.fetch;
    return vi.spyOn(globalThis, "fetch").mockImplementation(async (input, init) => {
      const url = input instanceof Request ? input.url : String(input);
      if (url === `https://${teamDomain}/cdn-cgi/access/certs`) return Response.json(jwks);
      return realFetch(input, init);
    });
  }

  afterEach(() => vi.restoreAllMocks());

  function accessToken(claims: { aud?: string; iss?: string; sub?: string } = {}) {
    return new SignJWT({ email: "ana@example.com" })
      .setProtectedHeader({ alg: "RS256", kid: "k1" })
      .setSubject(claims.sub ?? "access-user-1")
      .setAudience(claims.aud ?? aud)
      .setIssuer(claims.iss ?? `https://${teamDomain}`)
      .setIssuedAt()
      .setExpirationTime("1h")
      .sign(privateKey);
  }

  function me(headers: Record<string, string>) {
    return request("/api/me", { headers }, accessEnv);
  }

  it("accepts an Access JWT from either header and keys the user by sub", async () => {
    const certs = mockCerts();
    const token = await accessToken();
    const viaApp = await me({ "cf-access-token": token });
    expect(viaApp.status).toBe(200);
    expect(await viaApp.json()).toMatchObject({ id: "access-user-1", email: "ana@example.com" });
    expect((await me({ "Cf-Access-Jwt-Assertion": token })).status).toBe(200);
    expect(certs).toHaveBeenCalled();
  });

  it("rejects a wrong audience, a wrong issuer and a foreign key", async () => {
    mockCerts();
    expect((await me({ "cf-access-token": await accessToken({ aud: "other-app" }) })).status).toBe(401);
    expect(
      (await me({ "cf-access-token": await accessToken({ iss: "https://evil.cloudflareaccess.com" }) })).status,
    ).toBe(401);

    const stranger = await generateKeyPair("RS256");
    const foreign = await new SignJWT({ email: "ana@example.com" })
      .setProtectedHeader({ alg: "RS256", kid: "k1" })
      .setSubject("access-user-1")
      .setAudience(aud)
      .setIssuer(`https://${teamDomain}`)
      .setExpirationTime("1h")
      .sign(stranger.privateKey);
    expect((await me({ "cf-access-token": foreign })).status).toBe(401);
  });

  it("does not accept dev tokens", async () => {
    mockCerts();
    const { token } = await devLogin();
    expect((await me({ "cf-access-token": token })).status).toBe(401);
  });

  it("/auth/login forwards the Access assertion to the app redirect", async () => {
    mockCerts();
    const token = await accessToken();
    const res = await request(
      "/auth/login?redirect=pomodoru://auth",
      { headers: { "Cf-Access-Jwt-Assertion": token } },
      accessEnv,
    );
    expect(res.status).toBe(302);
    expect(new URL(res.headers.get("location")!).searchParams.get("token")).toBe(token);

    const missing = await request("/auth/login?redirect=pomodoru://auth", {}, accessEnv);
    expect(missing.status).toBe(401);
  });

  it("disables /auth/dev", async () => {
    const res = await request(
      "/auth/dev",
      { method: "POST", body: new URLSearchParams({ email: "a@example.com", redirect: "pomodoru://auth" }) },
      accessEnv,
    );
    expect(res.status).toBe(404);
  });
});
