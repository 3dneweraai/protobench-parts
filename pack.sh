#!/usr/bin/env bash
# Builds the code of the parts, checks every folder and writes
# protobench.library. With `check`, only says whether the file there is right.
set -euo pipefail
cd "$(dirname "$0")"

target=${CARGO_TARGET_DIR:-target}
crates=()
for code in parts/*/code; do
  id=$(basename "$(dirname "$code")")
  crates+=(--package "$id")
done
cargo build --release --locked --target wasm32-unknown-unknown "${crates[@]}"
for code in parts/*/code; do
  id=$(basename "$(dirname "$code")")
  cp "$target/wasm32-unknown-unknown/release/$id.wasm" "parts/$id/code.wasm"
done
cargo run --quiet --release --locked --package behaviour --bin pack -- "${1:-pack}" .
