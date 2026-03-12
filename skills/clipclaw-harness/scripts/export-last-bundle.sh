#!/usr/bin/env bash
set -euo pipefail

BUNDLE_NAME="${1:-quick-session}"
TARGET="${2:-claude-code}"
ITEM_REF="${3:-last:3}"
FORMAT="${4:-markdown}"

BUNDLE_ID=$(clipclaw bundle create "$BUNDLE_NAME" --target "$TARGET" | awk '/Created bundle/ {print $3}')
clipclaw bundle add "$BUNDLE_ID" "$ITEM_REF" --role context >/dev/null
clipclaw bundle export "$BUNDLE_ID" --format "$FORMAT" --stdout
