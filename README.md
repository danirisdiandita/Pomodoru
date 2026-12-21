# Pomodoru

A pomodoro timer with a GitHub-style focus heatmap, for Android and Linux, backed by a Cloudflare Worker.

- [`docs/architecture.md`](docs/architecture.md) describes the domain, the API and the sync model.
- [`DEPLOY.md`](DEPLOY.md) covers deploying the backend to Cloudflare.
- `moon run :dev` starts the backend, the Android app and the desktop app. Metro's keys don't work under it; see [`mobile/AGENTS.md`](mobile/AGENTS.md#commands).
