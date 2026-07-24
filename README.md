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
trunk serve
# → http://127.0.0.1:3000
```

Trunk proxies `/api/*` → `http://127.0.0.1:8080/*` (see `Trunk.toml`), so the browser stays same-origin and cookies work.

### Production build

```bash
trunk build --release
# static files in dist/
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

Set in `index.html` (or Docker build-args):

| Global | Default (dev) | Purpose |
|--------|----------------|---------|
| `window.NEXXUPP_API_URL` | `origin + "/api"` | Backend base URL |
| `window.NEXXUPP_CALENDAR_URL` | `http://localhost:3001` | Calendar product |

See [`.env.example`](./.env.example) for documentation of these values.

Backend `ALLOWED_ORIGINS` must include this app’s origin (`http://localhost:3000` for local).

---

## Repository layout

```
nexxupp-web/
├── src/
│   ├── api/              # HTTP client by backend domain (auth, oauth, news, …)
│   │   ├── client.rs     # Shared request/credentials/retry
│   │   ├── config.rs     # api_base_url()
│   │   └── {domain}/     # Domain modules
│   ├── pages/            # Route-level views
│   ├── components/       # Shared UI (navbar, hero, captcha, …)
│   ├── i18n/             # Locale enum + translate()
│   ├── app.rs            # Router + session refresh
│   ├── app_urls.rs       # window.NEXXUPP_* product URLs
│   ├── url_util.rs       # path_with_search / strip_query_param
│   ├── auth_session.rs   # Logged-in context
│   └── soft_load.rs      # Skeleton timing helpers
├── locales/              # en, es, fr, de, … JSON catalogs
├── style/tailwind.css
├── public/               # Static assets (hero, …)
├── deploy/nginx.conf     # SPA + healthz for Docker runtime
├── Trunk.toml            # Dev proxy + serve on :3000
├── Dockerfile            # trunk build → nginx
└── .github/workflows/    # CI (fmt/clippy/trunk) + GHCR publish
```

**Where to start**

| Task | Start here |
|------|------------|
| New page / route | `src/pages/`, register in `src/app.rs` + `i18n::is_known_route` |
| API endpoint client | `src/api/{domain}/` |
| OAuth consent UX | `src/pages/oauth.rs`, `src/api/oauth/` |
| Navbar / chrome | `src/components/navbar.rs` |
| Copy / i18n | `locales/*.json` (+ keys in all locales) |
| Dev API wiring | `Trunk.toml` proxy + `index.html` globals |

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
- `cargo clippy --target wasm32-unknown-unknown -- -D warnings`
- `cargo test` (host unit tests, e.g. `url_util`)
- `trunk build --release`
- Docker image published to GHCR on `main` / tags

Package lints: `[lints.rust] warnings = "deny"` in `Cargo.toml`.

---

## Notes

- Auth cookies are **HttpOnly**; the client uses `credentials: include` and periodic `refresh_session`.
- Locales other than `en` may lag on newer keys; English is the source of truth. Missing keys fall back via `translate()` behavior — keep new keys in **all** locale files when you add UI strings.
- Do not re-introduce a full calendar client here; use **calendar-web**.
