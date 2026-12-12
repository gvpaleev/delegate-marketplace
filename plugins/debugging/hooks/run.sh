#!/usr/bin/env bash
# Bootstrap launcher for the Rust hook logger.
#
# Builds the binary on first use (and when the source changes) into a per-user
# cache directory, then execs it. All hook logic lives in Rust in
# hooks/rust/src/main.rs; this script only guarantees the binary exists.
set -euo pipefail

root="${CLAUDE_PLUGIN_ROOT:-$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)}"
src="$root/hooks/rust"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/claude-debugging-hook"
bin="$cache/hook-logger"

needs_build=0
if [[ ! -x "$bin" ]]; then
  needs_build=1
elif [[ -n "$(find "$src/src" "$src/Cargo.toml" -newer "$bin" -print -quit 2>/dev/null)" ]]; then
  needs_build=1
fi

if [[ "$needs_build" -eq 1 ]]; then
  mkdir -p "$cache"
  CARGO_TARGET_DIR="$cache/target" cargo build --release --quiet --manifest-path "$src/Cargo.toml" >&2
  cp "$cache/target/release/hook-logger" "$bin"
  chmod +x "$bin"
fi

exec "$bin"
