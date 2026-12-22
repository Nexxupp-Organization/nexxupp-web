# Nexxupp Web

Next.js 16 marketing site for Nexxupp, with English, Japanese, Simplified Chinese, Korean, Hindi, Brazilian Portuguese, German, French, and Spanish UI localization.

## Requirements

- Node.js `>=20.9.0` (CI and Docker use Node 24; see `.nvmrc`)
- npm
- A running Nexxupp backend API for news content

## Local development

```bash
cp .env.example .env.local
npm ci
npm run dev
```

The dev server runs on `http://localhost:4000`.

### Environment variables

| Variable | Required | Description |
| --- | --- | --- |
| `NEXT_PUBLIC_API_URL` | Yes | Base URL of the Nexxupp backend API (defaults to `http://localhost:8080`). `NEXT_PUBLIC_*` values are inlined into client bundles at build time. |

## Scripts

| Command | Description |
| --- | --- |
| `npm run dev` | Start the development server on port 4000 |
| `npm run build` | Create a production build (`output: "standalone"`) |
| `npm start` | Start the production server locally |
| `npm run lint` | Run ESLint |
| `npx tsc --noEmit` | Type-check the project |
| `npm test` | Run production smoke tests against the built app (starts the app and a mock API) |

## CI/CD

- `.github/workflows/ci.yml` runs on every pull request and push to `main`:
  `npm ci`, TypeScript, ESLint, `npm audit --omit=dev`, `next build`, and smoke tests.
- `.github/workflows/docker.yml` builds and publishes a production container image to
  `ghcr.io/<owner>/<repo>` on pushes to `main`, version tags, and manual dispatch.
- The `main` branch is protected: changes require a pull request and passing CI.

### Container deployment

The image is a multi-stage build using the Next.js standalone output and runs as a
non-root user with a `/api/health` health check.

```bash
docker build -t nexxupp-web \
  --build-arg NEXT_PUBLIC_API_URL=https://api.example.com .
docker run --rm -p 3000:3000 nexxupp-web
```

Set the repository variable `NEXT_PUBLIC_API_URL` in GitHub so the container workflow
publishes images pointed at the production API.

## Security and operations

- Security headers (HSTS, `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`,
  `Permissions-Policy`, COOP, and a frame/object/base CSP) are configured in `next.config.ts`.
- `X-Powered-By` is disabled.
- Health check: `GET /api/health` returns `{ status: "ok", uptime, timestamp }` with
  `Cache-Control: no-store`.
- Public pages resolve locale per request and are server-rendered on demand; news fetches
  are cached with a 60-second revalidation window.
