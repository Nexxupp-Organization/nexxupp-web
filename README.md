# Nexxupp Frontend Workspace

Public marketing shell + account/auth + OAuth consent portal, plus the **Calendar** product app — one Cargo workspace, shared crates, per-app binaries.

**Stack:** Rust · Leptos 0.7 (CSR) · Trunk · Tailwind · multi-locale JSON i18n

**Backend:** [`nexxupp-backend`](https://github.com/nexxupp-HQ/nexxupp-backend)

---

## Table of Contents

- [What the Workspace Owns](#what-the-workspace-owns)
- [Quick Start](#quick-start)
- [Runtime Config](#runtime-config)
- [Repository Layout](#repository-layout)
- [Local Stack with Sibling Apps](#local-stack-with-sibling-apps)
- [CI / Quality Bar](#ci--quality-bar)
- [Desktop / Mobile (Tauri)](#desktop--mobile-tauri)
- [Notes](#notes)

---

## What the Workspace Owns

| App | Path | Notes |
|---|---|---|
| **web** | `apps/web/web` | Marketing pages, auth/register/login/MFA/account, `/oauth/authorize` consent |
| **calendar** | `apps/web/calendar` | Calendar product (events, members, share, realtime WebSocket) |
| desktop/mobile | `apps/tauri` | Tauri 2 shell (embeds `apps/web/web` dist) |

**Shared crates**

- `crates/app` — Leptos UI, i18n, auth session, soft-load
- `crates/api` — HTTP client for every backend domain incl. calendar
- `crates/core` — pure logic (url_util, event time formatting)
- `crates/calendar-widgets` — calendar UI as framework-neutral web components (`<lx-next-meeting>`, `<lx-event-card>`) via [`leptos-webcomponent`](https://github.com/Samujalphukan228/wc-bridge); build artifacts in `crates/calendar-widgets/www/`, TS types included

---

## Quick Start

### Prerequisites

- Rust stable + `wasm32-unknown-unknown` target
- [Trunk](https://trunkrs.dev/)
- Running **nexxupp-backend** on `:8080` (see that repo's Docker compose)

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

### Dev Servers

```bash
# Terminal 1 — API (from nexxupp-backend)
docker compose up -d   # or cargo run

# Terminal 2 — web shell
scripts/dev.sh            # → http://127.0.0.1:4000

# Terminal 3 — calendar app
scripts/dev-calendar.sh   # → http://127.0.0.1:3001
```

> Each app's Trunk config proxies `/api/*` → `http://127.0.0.1:8080/*`, so the browser stays same-origin and cookies/`credentials: include` work.

### Production Builds

```bash
scripts/build-web.sh          # trunk build --release → apps/web/web/dist
scripts/build-calendar.sh     # trunk build --release → apps/web/calendar/dist
```

### Docker

**Web shell (default target)**

```bash
docker build -t nexxupp-web \
  --build-arg NEXXUPP_API_URL=https://api.example.com \
  --build-arg NEXXUPP_CALENDAR_URL=https://calendar.example.com \
  .
docker run --rm -p 8088:80 nexxupp-web
```

**Calendar app**

```bash
docker build -t nexxupp-calendar --target calendar \
  --build-arg NEXXUPP_API_URL=https://api.example.com \
  --build-arg NEXXUPP_WS_URL=wss://api.example.com \
  --build-arg NEXXUPP_MAIN_URL=https://nexxupp.example.com \
  .
docker run --rm -p 8089:80 nexxupp-calendar
```

---

## Runtime Config

Set per-app globals in `apps/web/*/index.html` (or Docker build-args):

| Global | App | Default (dev) | Purpose |
|---|---|---|---|
| `window.NEXXUPP_API_URL` | web, calendar | origin + `"/api"` | Backend HTTP base |
| `window.NEXXUPP_CALENDAR_URL` | web | `http://localhost:3001` | Calendar product deep-link |
| `window.NEXXUPP_WS_URL` | calendar | `http://127.0.0.1:8080` | WebSocket base for realtime |
| `window.NEXXUPP_MAIN_URL` | calendar | `http://localhost:4000` | Web shell origin (OAuth / account) |

> Backend `ALLOWED_ORIGINS` must include this app's origin (`http://localhost:4000` and `http://localhost:3001` for local).

---

## Repository Layout

```
nexxupp-web/
├── Cargo.toml              # workspace manifest (+ shared deps / lints)
├── rust-toolchain.toml
├── crates/
│   ├── app/                # Shared Leptos frontend (pages, components, i18n, auth session)
│   │   ├── src/            #   app.rs, auth_session.rs, i18n/, components/, pages/, …
│   │   └── locales/        #   en, es, fr, de, … JSON catalogs (web + calendar keys)
│   ├── api/                # HTTP client by backend domain (auth, oauth, calendar, news, …)
│   │   ├── src/            #   client.rs, config.rs, oauth_client.rs, {domain}/…
│   │   └── src/calendar/   #   /calendar/* types + endpoint methods + WS url builders
│   └── core/                # Pure shared logic (url_util + tests; models/services later)
├── apps/
│   ├── web/                 # 🌐 Web apps (browser binaries) group
│   │   ├── web/             #   Web shell binary (Leptos CSR + Trunk) — port 4000
│   │   │   ├── src/main.rs  #     mounts nexxupp_app::app::App
│   │   │   ├── index.html   #     style/, public/, Trunk.toml, tailwind.config.js
│   │   │   └── dist/        #     trunk build output (gitignored)
│   │   └── calendar/        # 🗓️ Calendar product binary (Leptos CSR + Trunk) — port 3001
│   │       ├── src/         #     main.rs (thin) + app/pages/components; thin shims re-export
│   │       │                #     shared crates (api, oauth, auth_session, i18n, soft_load)
│   │       ├── index.html   #     style/, Trunk.toml, tailwind.config.js (editorial theme)
│   │       └── dist/        #     trunk build output (gitignored)
│   └── tauri/               # 📦 Desktop/mobile shell (Tauri 2; embeds apps/web/web dist)
├── scripts/                # dev.sh, dev-calendar.sh, build-web.sh, build-calendar.sh, …
├── deploy/nginx.conf       # SPA + healthz for Docker runtime
├── Dockerfile              # trunk build (web + calendar targets) → nginx
└── .github/workflows/      # CI (fmt/clippy/trunk for both apps)
```

### Where to Start

| Task | Start here |
|---|---|
| Web page / route | `crates/app/src/pages/`, register in `crates/app/src/app.rs` + `i18n::is_known_route` |
| Calendar UI | `apps/web/calendar/src/pages/calendar/` |
| API endpoint client | `crates/api/src/{domain}/` |
| OAuth consent UX | `crates/app/src/pages/oauth.rs`, `crates/api/src/oauth/` |
| OAuth PKCE client (product apps) | `crates/api/src/oauth_client.rs` |
| Calendar realtime WS | `crates/api/src/calendar/ics.rs` (url builders) + `apps/web/calendar/src/pages/calendar/realtime.rs` |
| Navbar / chrome | `crates/app/src/components/navbar.rs` |
| Copy / i18n | `crates/app/locales/*.json` (+ keys in all locales) |
| Dev API wiring | `apps/web/{web,calendar}/Trunk.toml` proxy + `index.html` globals |
| Desktop / mobile | `apps/tauri/` (see [Tauri](#desktop--mobile-tauri) below) |

### Commands

```bash
scripts/dev.sh              # trunk serve (web) — proxy /api → :8080
scripts/dev-calendar.sh     # trunk serve (calendar) — proxy /api → :8080
scripts/build-web.sh        # trunk build --release → apps/web/web/dist
scripts/build-calendar.sh   # trunk build --release → apps/web/calendar/dist
scripts/build-desktop.sh    # cargo tauri build (desktop)
scripts/build-mobile.sh     # cargo tauri build --target android/ios (requires SDK)
```

---

## Local Stack with Sibling Apps

| App | Port | Role |
|---|---|---|
| nexxupp-backend | 8080 | API + OAuth |
| **nexxupp-web** | **4000** | Shell / auth portal / OAuth consent |
| **nexxupp-calendar** | **3001** | Calendar product |

**Typical OAuth flow:** calendar → `/oauth/authorize` on the web shell → backend `/oauth/consent` → redirect back with a code (PKCE).

---

## CI / Quality Bar

Aligned with backend posture:

- `cargo fmt --check`
- `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings`
- `cargo test` (host unit tests, e.g. `crates/core/src/url_util.rs`)
- `trunk build --release` (run from `apps/web/web` and `apps/web/calendar`)
- Docker image published to GHCR on `main` / tags

Package lints: `[workspace.lints]` in root `Cargo.toml`.

---

## Desktop / Mobile (Tauri)

The `apps/tauri` shell embeds the web app built by `apps/web/web` (Trunk → `dist/`). It is a workspace member but excluded from `default-members`, so CI builds the web app only; Tauri needs extra system deps (e.g. `webkit2gtk` on Linux).

```bash
cargo install tauri-cli
cd apps/tauri
cargo tauri dev        # uses trunk serve + devUrl
scripts/build-desktop.sh   # desktop bundle
scripts/build-mobile.sh    # android/ios (needs Android SDK / Xcode)
```

See [v2.tauri.app](https://v2.tauri.app/) for platform prerequisites.

---

## Notes

- Web auth uses **HttpOnly cookies** (`credentials: include`); product apps use **OAuth bearer tokens** in localStorage. `crates/api/src/client.rs` handles both (`use_cookie_auth` vs `with_bearer_token`) and refreshes automatically on 401.
- Locales other than `en` may lag on newer keys; English is the source of truth. Missing keys fall back via `translate_for()` behavior — keep new keys in **all** locale files when you add UI strings.
- Add shared API/UI logic to `crates/*`; keep app-specific pages/components in the relevant `apps/*`.