# syntax=docker/dockerfile:1
# Production static build of nexxupp-web (Leptos CSR + Trunk → nginx).

FROM rust:1-bookworm AS builder

RUN rustup target add wasm32-unknown-unknown \
    && cargo install trunk --locked

WORKDIR /app
COPY . .

# Optional build-args for production window overrides injected into index.html
ARG NEXXUPP_API_URL=
ARG NEXXUPP_CALENDAR_URL=

RUN if [ -n "$NEXXUPP_API_URL" ]; then \
      sed -i "s|window.NEXXUPP_API_URL = window.location.origin + \"/api\";|window.NEXXUPP_API_URL = \"${NEXXUPP_API_URL}\";|" apps/web/index.html; \
    fi \
    && if [ -n "$NEXXUPP_CALENDAR_URL" ]; then \
      sed -i "s|window.NEXXUPP_CALENDAR_URL = window.NEXXUPP_CALENDAR_URL || \"http://localhost:3001\";|window.NEXXUPP_CALENDAR_URL = \"${NEXXUPP_CALENDAR_URL}\";|" apps/web/index.html; \
    fi \
    && cd apps/web && trunk build --release

FROM nginx:1.27-alpine AS runtime

COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=builder /app/apps/web/dist /usr/share/nginx/html

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD wget -qO- http://127.0.0.1/healthz || exit 1

CMD ["nginx", "-g", "daemon off;"]
