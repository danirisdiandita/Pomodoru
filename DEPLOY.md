# Deploying Pomodoru

Only the backend deploys. The Android APK is sideloaded and the desktop app is built locally, so neither has a release pipeline.

[`.github/workflows/backend.yml`](.github/workflows/backend.yml) does two jobs:

- **check** runs on every push to `main` or `local` and on every pull request. It runs typecheck, lint and tests for `packages/shared` and `backend`, then `wrangler deploy --dry-run` to prove the Worker bundles.
- **deploy** runs after check passes, on a push to `main` or a manual run on `main`. It first runs [`backend/scripts/check-deploy-config.sh`](backend/scripts/check-deploy-config.sh), which stops the job if the setup below is missing. It then applies the D1 migrations to the remote database and runs `wrangler deploy`.

Until you finish the steps below, a push to `main` fails at "Require deploy configuration", and nothing reaches Cloudflare.

## Before the first push to `main`

### 1. Cloudflare account

1. Sign in to the Cloudflare dashboard and open **Workers & Pages**. If the account has never used Workers, choose a `workers.dev` subdomain when it asks. The Worker will answer at `https://pomodoru.<subdomain>.workers.dev`.
2. Copy the **Account ID** from the Workers & Pages overview sidebar. You need it in step 3.

### 2. Create the D1 database and commit its id

```bash
cd backend
pnpm exec wrangler login
pnpm exec wrangler d1 create pomodoru
```

Copy the printed `database_id` into [`backend/wrangler.jsonc`](backend/wrangler.jsonc), replacing `00000000-0000-0000-0000-000000000000`, and commit it. The id is not a secret, because nothing can reach the database without an API token for your account.

Don't apply migrations by hand. The deploy job does it.

### 3. API token and GitHub secrets

1. In the Cloudflare dashboard, open **My Profile**, **API Tokens**, **Create Token**, and start from the **Edit Cloudflare Workers** template.
2. Add the permission **Account**, **D1**, **Edit**. The template doesn't include it, and the deploy job needs it to apply migrations.
3. Under **Account Resources**, pick only your account. Create the token and copy it.
4. Add both values as GitHub Actions secrets on `danirisdiandita/Pomodoru`. Either use the web UI at **Settings**, **Secrets and variables**, **Actions**, or run:

   ```bash
   gh secret set CLOUDFLARE_API_TOKEN     # paste the token
   gh secret set CLOUDFLARE_ACCOUNT_ID    # paste the account id
   ```

The deploy job runs in a GitHub environment named `production`, which GitHub creates on the first run. To approve each deploy by hand, open **Settings**, **Environments**, **production** and add yourself as a required reviewer. This is optional.

### 4. Prepare Google sign-in in Cloudflare Zero Trust

This step doesn't need the Worker yet.

1. Open **Zero Trust**, **Settings**, **Authentication**, **Login methods**, and add **Google**. Follow its OAuth client steps.
2. Note your team domain, shown as `<team>.cloudflareaccess.com` under **Settings**, **Custom Pages**. This is `ACCESS_TEAM_DOMAIN`.

### 5. Push to `main`

`main` on GitHub is an ancestor of `local`, so `local` fast-forwards onto it. Either push directly:

```bash
git push origin local:main
```

Or push `local` and open a pull request from `local` into `main`, so the check job runs before anything deploys:

```bash
git push origin local
gh pr create --base main --head local --fill
```

Watch the run under the repository's **Actions** tab. The first deploy creates the Worker.

## After the first deploy

The Worker is live but refuses every `/api` call with 500 `{"error":"invalid auth configuration: ..."}` until Access is configured. It fails closed, so nobody gets in.

### 6. Put Cloudflare Access in front of the Worker

Use one of these two options.

- **workers.dev hostname.** Open the Worker, then **Settings**, **Domains & Routes**. Find the `workers.dev` row and enable **Cloudflare Access**. That creates the Access application for you.
- **Custom domain.** Attach a domain from a zone you own under the same **Domains & Routes** page. Then open **Zero Trust**, **Access**, **Applications**, **Add an application**, **Self-hosted**. Set the hostname to the custom domain and leave the path empty, so `/auth/login` and `/api/*` are both covered.

Then, in the Access application:

1. Set the identity provider to Google only.
2. Add a policy with action **Allow** that includes **Emails**, set to your Google address.
3. Copy the application's **Audience (AUD) tag**. This is `ACCESS_AUD`.

### 7. Give the Worker its Access settings

```bash
cd backend
pnpm exec wrangler secret put ACCESS_TEAM_DOMAIN   # <team>.cloudflareaccess.com
pnpm exec wrangler secret put ACCESS_AUD           # the AUD tag from step 6
```

These are stored on the Worker in Cloudflare. CI deploys leave them alone, so you set them once. `AUTH_MODE=access` is already the default in `wrangler.jsonc`.

### 8. Check it works

```bash
curl https://pomodoru.<subdomain>.workers.dev/health
```

The answer is `{"ok":true}` if `/health` is outside Access, or a redirect to the Access login page if Access covers the whole hostname. Either way the Worker is up.

Then open `https://pomodoru.<subdomain>.workers.dev/auth/login?redirect=pomodoru://auth` in a browser. It should send you to Google, and after you sign in, try to open `pomodoru://auth?token=...`.

### 9. Point the apps at production

- **Android.** On the sign-in screen or in Settings, set the API URL to the Worker URL. To bake it into the APK instead, build with `EXPO_PUBLIC_API_URL=https://pomodoru.<subdomain>.workers.dev`.
- **Desktop.** Build the `.deb` with `POMODORU_API_URL=https://pomodoru.<subdomain>.workers.dev moon run desktop:package` and install it with `sudo apt install ./desktop/target/debian/pomodoru_*.deb`. The URL is compiled in. Setting `POMODORU_API_URL` when the app starts still overrides it.
- **macOS.** Build `Pomodoru.app` with `POMODORU_API_URL=https://pomodoru.<subdomain>.workers.dev moon run desktop:package-macos`, then copy it into Applications: `ditto desktop/target/macos/Pomodoru.app /Applications/Pomodoru.app`. The app is ad-hoc signed, so on another Mac the first launch needs right-click, **Open**.

Sign out and sign in again, so each app gets an Access token instead of a dev token.

## Every deploy after that

Merge into `main`, and the workflow deploys. To redeploy without a code change, run the workflow from the **Actions** tab on `main`.

Migrations run before the new code goes live, so for a short window the old Worker serves requests against the new schema. Keep each migration additive (new tables, new nullable columns). Remove a column in a later release, after no deployed code reads it.

A schema change goes through Drizzle. Edit `backend/src/db/schema.ts`, run `moon run backend:generate-migration`, and commit the new file in `backend/migrations/`.

## Rolling back

These touch production, so run them yourself.

- **Code.** `pnpm exec wrangler rollback` in `backend/` returns to the previous Worker version. It doesn't undo migrations.
- **Data.** D1 Time Travel restores the database to a point in time: `pnpm exec wrangler d1 time-travel restore pomodoru --timestamp=<unix seconds>`. Everything written after that point is lost.

## Deploying from your machine

`moon run backend:deploy` applies the remote migrations and deploys with your `wrangler login` session, skipping GitHub. Use it only when CI is unavailable, because it bypasses the checks.
