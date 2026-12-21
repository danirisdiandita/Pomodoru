#!/usr/bin/env bash
# Live smoke test: boots `wrangler dev` on a fresh local D1 and walks the main client flow over HTTP.
# Usage: bash scripts/smoke.sh   (PORT defaults to 8787)
set -euo pipefail

cd "$(dirname "$0")/.."
PORT="${PORT:-8787}"
BASE="http://127.0.0.1:${PORT}"
STATE="$(mktemp -d)"
LOG="${STATE}/wrangler.log"
export WRANGLER_HIDE_BANNER=true WRANGLER_SEND_METRICS=false

if curl -fs "${BASE}/health" >/dev/null 2>&1; then
  echo "port ${PORT} is already serving; stop it or set PORT" >&2
  exit 1
fi

test -f .dev.vars || cp .dev.vars.example .dev.vars

cleanup() {
  if [[ -n "${DEV_PGID:-}" ]]; then kill -- "-${DEV_PGID}" 2>/dev/null || true; fi
  rm -rf "${STATE}"
}
trap cleanup EXIT

pnpm exec wrangler d1 migrations apply pomodoru --local --force --persist-to "${STATE}" >/dev/null
setsid pnpm exec wrangler dev --port "${PORT}" --ip 0.0.0.0 --persist-to "${STATE}" >"${LOG}" 2>&1 &
DEV_PGID=$!

for _ in $(seq 1 60); do
  curl -fs "${BASE}/health" >/dev/null 2>&1 && break
  sleep 0.5
done
curl -fs "${BASE}/health" >/dev/null || { cat "${LOG}"; echo "wrangler dev did not come up" >&2; exit 1; }

fail() { echo "FAIL: $*" >&2; exit 1; }
step() { printf '\n== %s\n' "$*"; }
expect() {
  local out="$1" filter="$2" message="$3"
  echo "${out}"
  echo "${out}" | jq -e "${filter}" >/dev/null || fail "${message}"
}

step "GET /health"
curl -fsS "${BASE}/health"; echo

step "POST /auth/dev -> redirect with token"
LOCATION="$(curl -fsS -o /dev/null -D - -X POST \
  --data-urlencode "email=smoke@example.com" --data-urlencode "redirect=pomodoru://auth" "${BASE}/auth/dev" \
  | tr -d '\r' | sed -n 's/^location: //Ip')"
TOKEN="${LOCATION#*token=}"
echo "redirect: ${LOCATION%%token=*}token=<${#TOKEN} chars>"
[[ "${LOCATION}" == "pomodoru://auth?token=${TOKEN}" && -n "${TOKEN}" ]] || fail "redirect is not pomodoru://auth?token=<jwt>"

call() {
  local method="$1" path="$2" body="${3:-}"
  if [[ -n "${body}" ]]; then
    curl -fsS -X "${method}" -H "cf-access-token: ${TOKEN}" -H 'content-type: application/json' -d "${body}" "${BASE}${path}"
  else
    curl -fsS -X "${method}" -H "cf-access-token: ${TOKEN}" "${BASE}${path}"
  fi
}

step "401 without a token"
STATUS="$(curl -s -o /dev/null -w '%{http_code}' "${BASE}/api/me")"
echo "${STATUS}"
[[ "${STATUS}" == 401 ]] || fail "expected 401, got ${STATUS}"

TZ_NAME="Asia/Jakarta"
step "PATCH /api/me timeZone=${TZ_NAME}"
expect "$(call PATCH /api/me "{\"timeZone\":\"${TZ_NAME}\"}")" ".timeZone == \"${TZ_NAME}\"" "time zone not saved"

PROJECT_ID="$(cat /proc/sys/kernel/random/uuid)"
step "PUT /api/projects/${PROJECT_ID}"
expect "$(call PUT "/api/projects/${PROJECT_ID}" '{"name":"Smoke","description":"","targetMinutes":50,"weekdays":[0,1,2,3,4,5,6]}')" \
  ".id == \"${PROJECT_ID}\"" "project not stored"

NOW_MS="$(( $(date +%s) * 1000 ))"
TODAY="$(TZ="${TZ_NAME}" date +%F)"
# Two 25-minute sessions that both start today in Jakarta, so they count toward today's heatmap cell.
MIDNIGHT_MS="$(( $(TZ="${TZ_NAME}" date -d "${TODAY} 00:00" +%s) * 1000 ))"
S1_START=$(( MIDNIGHT_MS + (NOW_MS - MIDNIGHT_MS) / 3 ))
S2_START=$(( MIDNIGHT_MS + 2 * (NOW_MS - MIDNIGHT_MS) / 3 ))
S1="$(cat /proc/sys/kernel/random/uuid)"
S2="$(cat /proc/sys/kernel/random/uuid)"
SESSIONS="$(jq -nc --arg p "${PROJECT_ID}" --arg s1 "${S1}" --arg s2 "${S2}" \
  --argjson t1 "${S1_START}" --argjson t2 "${S2_START}" '{sessions: [
    {id: $s1, projectId: $p, startedAt: $t1, endedAt: ($t1 + 1500000), plannedSeconds: 1500, focusedSeconds: 1500, status: "completed", description: null},
    {id: $s2, projectId: $p, startedAt: $t2, endedAt: ($t2 + 1500000), plannedSeconds: 1500, focusedSeconds: 1500, status: "completed", description: "second"}
  ]}')"

step "POST /api/sessions/sync (first)"
FIRST="$(call POST /api/sessions/sync "${SESSIONS}")"; echo "${FIRST}"
step "POST /api/sessions/sync (retry, same payload)"
SECOND="$(call POST /api/sessions/sync "${SESSIONS}")"; echo "${SECOND}"
[[ "${FIRST}" == "${SECOND}" ]] || fail "retry returned different syncedIds"
echo "${FIRST}" | jq -e '.syncedIds | length == 2' >/dev/null || fail "expected 2 synced ids"

step "GET /api/sessions"
expect "$(call GET /api/sessions | jq -c '.items[] |= {id, localDate, focusedSeconds, description}')" \
  ".items | length == 2 and all(.localDate == \"${TODAY}\")" "expected exactly 2 sessions dated ${TODAY}"

step "GET /api/stats?year=${TODAY:0:4} (today ${TODAY})"
STATS="$(call GET "/api/stats?year=${TODAY:0:4}")"
echo "${STATS}" | jq -c "{totalMinutes, currentStreak, longestStreak, month, today: (.days[] | select(.date == \"${TODAY}\"))}"
echo "${STATS}" | jq -e ".days[] | select(.date == \"${TODAY}\") | .minutes == 50 and .target == 50 and .level == 4" >/dev/null \
  || fail "today should show 50 of 50 minutes"

RUN_ID="$(cat /proc/sys/kernel/random/uuid)"
TIMER="$(jq -nc --arg r "${RUN_ID}" --arg p "${PROJECT_ID}" --argjson t "${NOW_MS}" '{state: {status: "running", resumedAt: $t, updatedAt: $t,
  run: {id: $r, phase: "focus", projectId: $p, startedAt: $t, plannedSeconds: 1500, accumulatedSeconds: 0, description: null, completedFocusCount: 0}}}')"
step "PUT /api/timer (newer)"
call PUT /api/timer "${TIMER}" | jq -c '.state | {status, updatedAt}'
step "PUT /api/timer (stale idle state, must lose)"
expect "$(call PUT /api/timer '{"state":{"status":"idle","completedFocusCount":0,"lastPhase":null,"updatedAt":1}}' | jq -c '.state | {status, updatedAt}')" \
  '.status == "running"' "stale timer write won"
step "GET /api/timer"
expect "$(call GET /api/timer | jq -c '.state | {status, updatedAt, runId: .run.id}')" ".runId == \"${RUN_ID}\"" "timer not stored"
printf '\nSMOKE OK\n'
