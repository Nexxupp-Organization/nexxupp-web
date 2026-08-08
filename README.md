# Nexxupp Web

Public marketing shell + account/auth + OAuth consent portal for the Nexxupp platform.

**Stack:** Rust · Leptos 0.7 (CSR) · Trunk · Tailwind · multi-locale JSON i18n

**Backend:** [`nexxupp-backend`](https://github.com/nexxupp-HQ/nexxupp-backend)  
**Calendar product UI:** [`calendar-web`](https://github.com/nexxupp-HQ/calendar-web) (standalone; not embedded here)

---

## What this app owns

| Area | Notes |
|------|--------|
| Marketing pages | Home, about, news, products, legal, contact |
| Auth | Register / login / MFA / sessions / account settings |
| OAuth authorize | `/oauth/authorize` — consent for first-party apps (e.g. `calendar-web`) |
| Product deep-links | Calendar opens `NEXXUPP_CALENDAR_URL` (separate app) |

Calendar REST/UI was intentionally moved out of this repo into **calendar-web**.

---

## Quick start

### Prerequisites

- Rust stable + `wasm32-unknown-unknown` target  
- [Trunk](https://trunkrs.dev/)  
- Running **nexxupp-backend** on `:8080` (see that repo’s Docker compose)

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

### Dev server

```bash
# Terminal 1 — API (from nexxupp-backend)
docker compose up -d   # or cargo run

# Terminal 2 — this app
cd nexxupp-web
trunk serve --config apps/web/Trunk.toml
# → http://127.0.0.1:4000
```

Trunk proxies `/api/*` → `http://127.0.0.1:8080/*` (see `apps/web/Trunk.toml`), so the browser stays same-origin and cookies work.

### Production build

```bash
trunk build --release --config apps/web/Trunk.toml
# static files in apps/web/dist/
```

### Docker

```bash
docker build -t nexxupp-web \
  --build-arg NEXXUPP_API_URL=https://api.example.com \
  --build-arg NEXXUPP_CALENDAR_URL=https://calendar.example.com \
  .
docker run --rm -p 8088:80 nexxupp-web
```

---

## Runtime config

Set in `apps/web/index.html` (or Docker build-args):

| Global | Default (dev) | Purpose |
|--------|----------------|---------|
| `window.NEXXUPP_API_URL` | `origin + "/api"` | Backend base URL |
| `window.NEXXUPP_CALENDAR_URL` | `http://localhost:3001` | Calendar product |

See [`.env.example`](./.env.example) for documentation of these values.

Backend `ALLOWED_ORIGINS` must include this app’s origin (`http://localhost:3000` for local).

---

## Repository layout

Cargo workspace — shared crates under `crates/`, platform binaries under `apps/`.

```
nexxupp-web/
├── Cargo.toml              # workspace manifest (+ shared deps / lints)
├── rust-toolchain.toml
├── crates/
│   ├── app/                # Shared Leptos frontend (pages, components, i18n)
│   │   ├── src/            #   app.rs, auth_session.rs, components/, pages/, …
│   │   └── locales/        #   en, es, fr, de, … JSON catalogs
│   ├── api/                # HTTP client by backend domain (auth, oauth, news, …)
│   │   └── src/            #   client.rs, config.rs, {domain}/…
│   └── core/               # Pure shared logic (url_util + tests; models/services later)
├── apps/
│   ├── web/                # 🌐 Web app binary (Leptos CSR + Trunk)
│   │   ├── src/main.rs     #   mounts nexxupp_app::app::App
│   │   ├── index.html      #   style/, public/, Trunk.toml, tailwind.config.js
│   │   └── dist/           #   trunk build output (gitignored)
│   └── tauri/              # 📦 Desktop/mobile shell (Tauri 2; embeds apps/web dist)
├── scripts/                # dev.sh, build-web.sh, build-desktop.sh, build-mobile.sh
├── deploy/nginx.conf       # SPA + healthz for Docker runtime
├── Dockerfile              # trunk build (apps/web) → nginx
└── .github/workflows/      # CI (fmt/clippy/trunk) + GHCR publish
```

**Where to start**

| Task | Start here |
|------|------------|
| New page / route | `crates/app/src/pages/`, register in `crates/app/src/app.rs` + `i18n::is_known_route` |
| API endpoint client | `crates/api/src/{domain}/` |
| OAuth consent UX | `crates/app/src/pages/oauth.rs`, `crates/api/src/oauth/` |
| Navbar / chrome | `crates/app/src/components/navbar.rs` |
| Copy / i18n | `crates/app/locales/*.json` (+ keys in all locales) |
| Dev API wiring | `apps/web/Trunk.toml` proxy + `apps/web/index.html` globals |
| Desktop/mobile | `apps/tauri/` (see Tauri docs below) |

**Commands**

```bash
scripts/dev.sh            # trunk serve (web) — proxy /api → :8080
scripts/build-web.sh      # trunk build --release → apps/web/dist
scripts/build-desktop.sh  # cargo tauri build (desktop)
scripts/build-mobile.sh   # cargo tauri build --target android/ios (requires SDK)
```

---

## Local stack with sibling apps

| App | Port | Role |
|-----|------|------|
| nexxupp-backend | 8080 | API + OAuth |
| **nexxupp-web** | **3000** | This shell / auth portal |
| calendar-web | 3001 | Calendar product |

Typical OAuth flow: calendar-web → `/oauth/authorize` on this app → backend `/oauth/consent` → redirect back with code.

---

## CI / quality bar

Aligned with backend posture:

- `cargo fmt --check`
- `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings`
- `cargo test` (host unit tests, e.g. `crates/core/src/url_util.rs`)
- `trunk build --release` (run from `apps/web`)
- Docker image published to GHCR on `main` / tags

Package lints: `[workspace.lints]` in root `Cargo.toml`.

---

## Desktop / mobile (Tauri)

The `apps/tauri` shell embeds the web app built by `apps/web` (Trunk → `dist/`).
It is a workspace member but excluded from `default-members`, so CI builds the
web app only; Tauri needs extra system deps (e.g. `webkit2gtk` on Linux).

```bash
cargo install tauri-cli
cd apps/tauri
cargo tauri dev        # uses trunk serve + devUrl
scripts/build-desktop.sh   # desktop bundle
scripts/build-mobile.sh    # android/ios (needs Android SDK / Xcode)
```

See https://v2.tauri.app/ for platform prerequisites.

---

## Notes

- Auth cookies are **HttpOnly**; the client uses `credentials: include` and periodic `refresh_session`.
- Locales other than `en` may lag on newer keys; English is the source of truth. Missing keys fall back via `translate()` behavior — keep new keys in **all** locale files when you add UI strings.
- Do not re-introduce a full calendar client here; use **calendar-web**.
