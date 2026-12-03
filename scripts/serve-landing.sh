#!/usr/bin/env sh
set -eu

PORT="${1:-4173}"
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

cargo xtask generate
cargo xtask serve "$PORT"
