#!/usr/bin/env bash
set -euo pipefail

ROOT=""
LOCKED="--locked"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --root)
      ROOT="$2"
      shift 2
      ;;
    --no-locked)
      LOCKED=""
      shift
      ;;
    -h|--help)
      cat <<'USAGE'
Usage: ./scripts/install-cli.sh [--root DIR] [--no-locked]

Installs the local ClipClaw CLI with cargo.

Options:
  --root DIR    Install into a custom cargo root
  --no-locked   Skip Cargo.lock enforcement
USAGE
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      exit 1
      ;;
  esac
done

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo is required to install ClipClaw from source." >&2
  exit 2
fi

CMD=(cargo install --path .)
if [[ -n "$LOCKED" ]]; then
  CMD+=("$LOCKED")
fi
if [[ -n "$ROOT" ]]; then
  CMD+=(--root "$ROOT")
fi

printf 'Running: '
printf '%q ' "${CMD[@]}"
printf '
'
"${CMD[@]}"

echo "ClipClaw CLI installed successfully."
echo "Verify with: clipclaw --version"
