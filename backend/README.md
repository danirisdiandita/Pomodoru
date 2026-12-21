# Pomodoru backend

A Cloudflare Worker (Hono, Drizzle, D1) that serves the HTTP API in [`docs/architecture.md`](../docs/architecture.md). The same code and migrations run locally on wrangler's D1 simulator and on real Cloudflare Workers with D1.

Requires Node 22.19 or newer. Wrangler 4 refuses older versions.

## Run locally

```bash
moon run backend:dev
```

This creates `.dev.vars` from `.dev.vars.example` if it is missing, applies the migrations to the local D1 under `.wrangler/state`, and starts `wrangler dev` on `0.0.0.0:8787`. The Android emulator reaches it at `http://10.0.2.2:8787`, and a phone on the same LAN at `http://<your-ip>:8787`.

Local auth is `AUTH_MODE=dev`. Open `http://localhost:8787/auth/login?redirect=pomodoru://auth`, enter any email, and the redirect carries a 30-day HS256 token. Send it as `cf-access-token` on `/api/*` calls.

| task | what it does |
| --- | --- |
| `moon run backend:dev` | local migrations, then `wrangler dev` |
| `moon run backend:test` | vitest inside workerd with a real local D1 and the migrations applied |
| `moon run backend:typecheck` | `tsc --noEmit` |
| `moon run backend:lint` | oxlint |
| `moon run backend:build` | `wrangler deploy --dry-run --outdir dist`, proves the Worker bundles for Cloudflare |
| `moon run backend:smoke` | `scripts/smoke.sh`, boots `wrangler dev` on a throwaway D1 and walks login, projects, sync, stats and timer over HTTP |
| `moon run backend:generate-migration` | `drizzle-kit generate` after a change to `src/db/schema.ts` |
| `moon run backend:migrate-local` | apply migrations to the local D1 |
| `moon run backend:migrate-remote` | apply migrations to the real D1 (needs `wrangler login`) |
| `moon run backend:deploy` | `migrate-remote`, then `wrangler deploy` (needs `wrangler login`). CI normally does this, see [`DEPLOY.md`](../DEPLOY.md) |

Schema changes go through Drizzle: edit `src/db/schema.ts`, run `generate-migration`, commit the new SQL file in `migrations/`. Wrangler applies them in order and records them in the `d1_migrations` table, locally and remotely.

## Deploy to Cloudflare

GitHub Actions deploys on every push to `main`. The one-time setup and the rollback steps are in [`DEPLOY.md`](../DEPLOY.md).

## Client notes

- Errors are always `{ "error": string }`: 400 for a body, query or path that fails the shared zod schema (or malformed JSON), 401 for a missing or invalid token, 404 for a row that is not yours, 409 for `PUT /api/projects/:id` with an id another user owns.
- `POST /api/sessions/sync` validates the whole batch first. One malformed session fails the batch with 400, so parse each session with `FocusSessionInput` before it enters the outbox. A well-formed session whose project is not one of the user's projects, or whose id already belongs to another user, is left out of `syncedIds` while the rest of the batch is stored. Retrying it cannot succeed, so move ids the server left out of `syncedIds` out of the outbox into a rejected list the UI can show, instead of resending them forever.
- `PUT /api/timer` always answers with the stored state. When it differs from what you sent, the server had a newer one: adopt it.
