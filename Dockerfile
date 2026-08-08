# syntax=docker/dockerfile:1
# Production static builds of the Nexxupp frontends (Leptos CSR + Trunk → nginx).
#
# Two deployable targets:
#   docker build -t nexxupp-web       .            # web shell / auth portal (default)
#   docker build -t nexxupp-calendar --target calendar .

FROM rust:1-bookworm AS builder

RUN rustup target add wasm32-unknown-unknown \
    && cargo install trunk --locked

WORKDIR /app
COPY . .

FROM builder AS build-web
ARG NEXXUPP_API_URL=
ARG NEXXUPP_CALENDAR_URL=
RUN if [ -n "$NEXXUPP_API_URL" ]; then \
      sed -i "s|window.NEXXUPP_API_URL = window.location.origin + \"/api\";|window.NEXXUPP_API_URL = \"${NEXXUPP_API_URL}\";|" apps/web/web/index.html; \
    fi \
    && if [ -n "$NEXXUPP_CALENDAR_URL" ]; then \
      sed -i "s|window.NEXXUPP_CALENDAR_URL = window.NEXXUPP_CALENDAR_URL || \"http://localhost:3001\";|window.NEXXUPP_CALENDAR_URL = \"${NEXXUPP_CALENDAR_URL}\";|" apps/web/web/index.html; \
    fi \
    && cd apps/web/web && trunk build --release

FROM builder AS build-calendar
ARG NEXXUPP_API_URL=
ARG NEXXUPP_WS_URL=
ARG NEXXUPP_MAIN_URL=
RUN if [ -n "$NEXXUPP_API_URL" ]; then \
      sed -i "s|window.NEXXUPP_API_URL = window.NEXXUPP_API_URL || (window.location.origin + \"/api\");|window.NEXXUPP_API_URL = \"${NEXXUPP_API_URL}\";|" apps/web/calendar/index.html; \
    fi \
    && if [ -n "$NEXXUPP_WS_URL" ]; then \
      sed -i "s|window.NEXXUPP_WS_URL = window.NEXXUPP_WS_URL || \"http://127.0.0.1:8080\";|window.NEXXUPP_WS_URL = \"${NEXXUPP_WS_URL}\";|" apps/web/calendar/index.html; \
    fi \
    && if [ -n "$NEXXUPP_MAIN_URL" ]; then \
      sed -i "s|window.NEXXUPP_MAIN_URL = window.NEXXUPP_MAIN_URL || \"http://localhost:4000\";|window.NEXXUPP_MAIN_URL = \"${NEXXUPP_MAIN_URL}\";|" apps/web/calendar/index.html; \
    fi \
    && cd apps/web/calendar && trunk build --release

FROM nginx:1.27-alpine AS runtime-calendar
COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build-calendar /app/apps/web/calendar/dist /usr/share/nginx/html
EXPOSE 80
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD wget -qO- http://127.0.0.1/healthz || exit 1
CMD ["nginx", "-g", "daemon off;"]

# Default build target = web shell (this stage is last).
FROM nginx:1.27-alpine AS runtime-web
COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build-web /app/apps/web/web/dist /usr/share/nginx/html
EXPOSE 80
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD wget -qO- http://127.0.0.1/healthz || exit 1
CMD ["nginx", "-g", "daemon off;"]
