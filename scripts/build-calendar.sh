#!/usr/bin/env bash
set -euo pipefail

# Production static build of the calendar app (output: apps/calendar/dist).
cd "$(dirname "$0")/../apps/calendar"
exec trunk build --release
