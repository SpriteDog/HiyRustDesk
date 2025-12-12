#!/usr/bin/env bash
set -e
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v cargo-watch >/dev/null 2>&1; then
  cargo install cargo-watch
fi
exec cargo watch -q -x "run --release"
