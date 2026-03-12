#!/usr/bin/env bash
set -euo pipefail

TARGET="${1:-codex}"
TARGET_DIR=""
SOURCE_DIR="skills/clipclaw-harness"

case "$TARGET" in
  codex)
    TARGET_DIR="${CODEX_HOME:-$HOME/.codex}/skills/clipclaw-harness"
    ;;
  agents)
    TARGET_DIR="${AGENTS_HOME:-$HOME/.agents}/skills/clipclaw-harness"
    ;;
  path)
    if [[ $# -lt 2 ]]; then
      echo "Usage: ./scripts/install-skill.sh path /absolute/or/custom/skill-dir" >&2
      exit 1
    fi
    TARGET_DIR="$2/clipclaw-harness"
    ;;
  -h|--help)
    cat <<'USAGE'
Usage:
  ./scripts/install-skill.sh codex
  ./scripts/install-skill.sh agents
  ./scripts/install-skill.sh path /custom/skills/dir
USAGE
    exit 0
    ;;
  *)
    echo "Unknown target: $TARGET" >&2
    exit 1
    ;;
esac

mkdir -p "$(dirname "$TARGET_DIR")"
rm -rf "$TARGET_DIR"
cp -R "$SOURCE_DIR" "$TARGET_DIR"

echo "Installed ClipClaw skill to: $TARGET_DIR"
