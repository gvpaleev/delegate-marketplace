#!/usr/bin/env bash
# Bootstrap launcher for the per-event Rust hook binaries.
#
# Usage: run.sh <binary-name>   (e.g. session-start, pre-tool-use)
#
# Builds all binaries on first use (and when the source changes) into a
# per-user cache directory, then execs the requested one. All hook logic
# lives in Rust: src/lib.rs plus one tiny src/bin/<event>.rs per event; this
# script only guarantees the binaries exist.
set -euo pipefail

root="${CLAUDE_PLUGIN_ROOT:-$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)}"
src="$root/hooks/rust"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/claude-debugging-hook"
stamp="$cache/.build-stamp"
name="${1:-}"

if [[ -z "$name" ]]; then
  echo "hook-logger: event binary name argument is required" >&2
  exit 0
fi

needs_build=0
if [[ ! -f "$stamp" ]]; then
  needs_build=1
elif [[ -n "$(find "$src/src" "$src/Cargo.toml" "$src/Cargo.lock" -newer "$stamp" -print -quit 2>/dev/null)" ]]; then
  needs_build=1
fi

if [[ "$needs_build" -eq 1 ]]; then
  mkdir -p "$cache"
  if ! CARGO_TARGET_DIR="$cache/target" cargo build --release --quiet --bins --manifest-path "$src/Cargo.toml" >&2; then
    # A hook must never block the event; log the failure and exit cleanly.
    echo "hook-logger: build failed; event is not logged" >&2
    exit 0
  fi
  touch "$stamp"
fi

bin="$cache/target/release/$name"
if [[ ! -x "$bin" ]]; then
  echo "hook-logger: unknown binary '$name' at $bin" >&2
  exit 0
fi

exec "$bin"
