#!/usr/bin/env bash
# Pull latest (if git remote exists) and reinstall the binary.
# Notes under the platform data dir are never modified.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  if git remote get-url origin >/dev/null 2>&1; then
    echo "==> Pulling latest from origin…"
    git pull --ff-only || git pull
  else
    echo "==> No origin remote; updating from local sources only."
  fi
fi

exec "$ROOT/scripts/install-linux.sh"
