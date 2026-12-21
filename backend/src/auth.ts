import { AuthDevForm, AuthLoginQuery } from "@pomodoru/shared";
import { Hono } from "hono";
import { HTTPException } from "hono/http-exception";
import { createRemoteJWKSet, jwtVerify, SignJWT } from "jose";
import { z } from "zod";
import { AuthConfig, type Bindings } from "./env";
import { parse } from "./validate";

export type Identity = { sub: string; email: string };

type Verifier = {
  config: AuthConfig;
  verify: (token: string) => Promise<Identity | null>;
};

const Claims = z.object({ sub: z.string().min(1), email: z.string() });

function claimsOrNull(payload: unknown): Identity | null {
  const claims = Claims.safeParse(payload);
  return claims.success ? claims.data : null;
}

function createVerifier(config: AuthConfig): Verifier {
  if (config.AUTH_MODE === "dev") {
    const key = new TextEncoder().encode(config.DEV_JWT_SECRET);
    return {
      config,
      verify: (token) =>
        jwtVerify(token, key, { algorithms: ["HS256"] }).then(
          ({ payload }) => claimsOrNull(payload),
          () => null,
        ),
    };
  }
  const issuer = `https://${config.ACCESS_TEAM_DOMAIN}`;
  const jwks = createRemoteJWKSet(new URL(`${issuer}/cdn-cgi/access/certs`));
  return {
    config,
    verify: (token) =>
      jwtVerify(token, jwks, { audience: config.ACCESS_AUD, issuer }).then(
        ({ payload }) => claimsOrNull(payload),
        () => null,
      ),
  };
}

// Keyed by the auth vars so the remote JWKS cache survives across requests in one isolate.
const verifiers = new Map<string, Verifier>();

export function verifierFor(env: Bindings): Verifier {
  const config = AuthConfig.safeParse(env);
  if (!config.success) {
    throw new HTTPException(500, { message: `invalid auth configuration: ${config.error.message}` });
  }
  const key = JSON.stringify(config.data);
  let verifier = verifiers.get(key);
  if (!verifier) {
    verifier = createVerifier(config.data);
    verifiers.set(key, verifier);
  }
  return verifier;
}

export function tokenFrom(headers: Headers): string | null {
  return headers.get("cf-access-token") ?? headers.get("cf-access-jwt-assertion");
}

// String append, not URL: workerd's URL rewrites `pomodoru://auth` to `pomodoru://auth/`.
function redirectWithToken(redirect: string, token: string): string {
  return `${redirect}${redirect.includes("?") ? "&" : "?"}token=${encodeURIComponent(token)}`;
}

const DEV_TOKEN_TTL = "30d";

function devLoginPage(redirect: string): string {
  const escaped = redirect.replace(/[&<>"']/g, (ch) => `&#${ch.charCodeAt(0)};`);
  return `<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Pomodoru dev sign-in</title></head>
<body style="font-family: Inter, system-ui, sans-serif; max-width: 22rem; margin: 4rem auto;">
<h1>Pomodoru</h1>
<p>Dev sign-in. Any email works.</p>
<form method="post" action="/auth/dev">
<input type="hidden" name="redirect" value="${escaped}">
<label>Email <input type="email" name="email" required autofocus></label>
<button type="submit">Sign in</button>
</form>
</body>
</html>`;
}

export const authRoutes = new Hono<{ Bindings: Bindings }>()
  .get("/login", parse("query", AuthLoginQuery), async (c) => {
    const { redirect } = c.req.valid("query");
    const verifier = verifierFor(c.env);
    if (verifier.config.AUTH_MODE === "dev") return c.html(devLoginPage(redirect));
    // Access sits in front of this route, so the assertion is already on the request.
    const token = tokenFrom(c.req.raw.headers);
    if (!token || !(await verifier.verify(token))) {
      return c.json({ error: "missing or invalid Cloudflare Access assertion" }, 401);
    }
    return c.redirect(redirectWithToken(redirect, token), 302);
  })
  .post("/dev", parse("form", AuthDevForm), async (c) => {
    const { config } = verifierFor(c.env);
    if (config.AUTH_MODE !== "dev") return c.json({ error: "not found" }, 404);
    const { email, redirect } = c.req.valid("form");
    const token = await new SignJWT({ email })
      .setProtectedHeader({ alg: "HS256" })
      .setSubject(`dev:${email}`)
      .setIssuedAt()
      .setExpirationTime(DEV_TOKEN_TTL)
      .sign(new TextEncoder().encode(config.DEV_JWT_SECRET));
    return c.redirect(redirectWithToken(redirect, token), 302);
  });
