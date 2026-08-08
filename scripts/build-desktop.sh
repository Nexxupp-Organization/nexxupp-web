#!/usr/bin/env bash
set -euo pipefail

# Desktop build via Tauri. Prereqs: tauri-cli + platform system deps
# (e.g. webkit2gtk on Linux). Run `cargo install tauri-cli` first.
cd "$(dirname "$0")/../apps/tauri"
exec cargo tauri build "$@"
