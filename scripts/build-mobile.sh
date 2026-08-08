#!/usr/bin/env bash
set -euo pipefail

# Mobile build via Tauri. Prereqs: tauri-cli, Android SDK / Xcode.
# See https://v2.tauri.app/start/prerequisites/ for platform setup.
cd "$(dirname "$0")/../apps/tauri"
exec cargo tauri "$@"
