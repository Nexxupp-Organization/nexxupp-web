#!/usr/bin/env bash
set -euo pipefail

# Production static build of the web app (output: apps/web/web/dist).
cd "$(dirname "$0")/../apps/web/web"
exec trunk build --release
