#!/usr/bin/env bash
set -euo pipefail

# Dev server for the calendar app (Leptos CSR). Requires the backend on :8080.
# See README for the sibling-app port table.
cd "$(dirname "$0")/../apps/calendar"
exec trunk serve
