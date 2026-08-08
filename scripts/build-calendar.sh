#!/usr/bin/env bash
set -euo pipefail

# Production static build of the calendar app (output: apps/web/calendar/dist).
cd "$(dirname "$0")/../apps/web/calendar"
exec trunk build --release
