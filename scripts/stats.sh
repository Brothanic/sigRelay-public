#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! command -v tokei >/dev/null 2>&1; then
  echo "error: tokei is required. Install it with: brew install tokei" >&2
  exit 1
fi

python3 scripts/stats_report.py --print-summary "$@"
