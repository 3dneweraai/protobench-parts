#!/usr/bin/env bash
# Compiles the sketches in the `tests` of the parts, those that were written
# after their programs, or all of them with `all`. It takes arduino-cli, with
# the core arduino:avr and the libraries the sketches ask for.
set -euo pipefail
cd "$(dirname "$0")"

cli=${ARDUINO_CLI:-arduino-cli}
made=$(mktemp -d)
trap 'rm -rf "$made"' EXIT
for sketch in parts/*/tests/*.ino; do
  at=${sketch%.ino}
  name=$(basename "$at")
  if [[ ${1:-} != all && $at.hex -nt $sketch ]]; then
    continue
  fi
  board=uno
  if grep -q '"board": "mega"' "$at.json"; then
    board=mega
  fi
  # A sketch is a folder of its name.
  mkdir -p "$made/$name"
  cp "$sketch" "$made/$name/$name.ino"
  "$cli" compile --fqbn "arduino:avr:$board" --output-dir "$made/out" "$made/$name"
  cp "$made/out/$name.ino.hex" "$at.hex"
  rm -rf "$made/$name" "$made/out"
done
