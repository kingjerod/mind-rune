#!/usr/bin/env bash
# Takes the README's screenshots from the demo's readme scenes, in Slate unless named otherwise.
# Headless: no window opens and the real agent is never started.
# Usage: scripts/readme-screenshots.sh [OUT_DIR]   (default: docs/images)
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-docs/images}"
mkdir -p "$out"
cargo build -q -p mindrune
dirs_root="$(mktemp -d)"
trap 'rm -rf "$dirs_root"' EXIT
shot() {
  theme="${THEME:-dark}"
  RUNE_DIRS_ROOT="$dirs_root" ./target/debug/mindrune --demo --scene "$1" --theme "$theme" \
    --snap "$out/$2.png" "${@:3}" 2>/dev/null
}
shot readme-tiles tiles --size 1800x900
shot readme-panel panel --size 1800x900
# The task list slides in after the first frame.
shot readme-tasks tasks --at 1
# Four tiles, the last two stacked, in each built-in theme: Slate, plain Dark and Light.
shot readme-four four-slate --size 1800x900
shot readme-four-plain-dark four-dark --size 1800x900
THEME=light shot readme-four four-light --size 1800x900
echo "Screenshots written to $out"
