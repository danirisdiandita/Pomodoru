#!/usr/bin/env bash
set -u
cd "$(dirname "$0")/.."

fail=0
error() {
  echo "::error::$1"
  fail=1
}

if grep -q '"database_id": "00000000-0000-0000-0000-000000000000"' wrangler.jsonc; then
  error "backend/wrangler.jsonc still has the placeholder database_id. Run 'wrangler d1 create pomodoru' and commit the printed id (DEPLOY.md step 2)."
fi
[ -n "${CLOUDFLARE_API_TOKEN:-}" ] || error "CLOUDFLARE_API_TOKEN is not set. Add it as a GitHub Actions secret (DEPLOY.md step 3)."
[ -n "${CLOUDFLARE_ACCOUNT_ID:-}" ] || error "CLOUDFLARE_ACCOUNT_ID is not set. Add it as a GitHub Actions secret (DEPLOY.md step 3)."

[ "$fail" -eq 0 ] && echo "deploy configuration ok"
exit "$fail"
