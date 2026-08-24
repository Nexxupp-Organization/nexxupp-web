#!/usr/bin/env bash
# Builds the nexcom Next.js app AND bundles its React components into
# standalone web components the Leptos frontends can embed.
#
#   scripts/build-nexcom.sh
#
# Outputs:
#   nexcom/out/              static Next.js export (dev/preview site)
#   nexcom/public/wc/all.js  single bundle of all <rx-*> web components
set -euo pipefail

cd "$(dirname "$0")/../nexcom"

npm ci
npm run build
npm run bundle

echo "nexcom built -> out/ (Next.js preview), components -> public/wc/"