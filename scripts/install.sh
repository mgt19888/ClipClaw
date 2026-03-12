#!/usr/bin/env bash
set -euo pipefail

REPO="${CLIPCLAW_REPOSITORY:-mgt19888/ClipClaw}"
VERSION="${1:-latest}"
INSTALL_DIR="${CLIPCLAW_INSTALL_DIR:-$HOME/.local/bin}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Required command not found: $1" >&2
    exit 2
  fi
}

path_contains() {
  case ":$PATH:" in
    *":$1:"*) return 0 ;;
    *) return 1 ;;
  esac
}

need_cmd curl
need_cmd tar
need_cmd install
need_cmd awk

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin) OS_TAG="apple-darwin" ;;
  Linux) OS_TAG="unknown-linux-gnu" ;;
  *) echo "Unsupported OS: $OS" >&2; exit 2 ;;
esac

case "$ARCH" in
  x86_64|amd64) ARCH_TAG="x86_64" ;;
  arm64|aarch64)
    if [[ "$OS" == "Darwin" ]]; then
      ARCH_TAG="aarch64"
    else
      echo "Prebuilt Linux arm64 binaries are not published yet. Use the source install path for now." >&2
      exit 2
    fi
    ;;
  *) echo "Unsupported architecture: $ARCH" >&2; exit 2 ;;
esac

if [[ "$VERSION" == "latest" ]]; then
  VERSION="$({
    curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" |
      awk -F '"' '/tag_name/ { print $4; exit }'
  })"
fi

if [[ -z "$VERSION" ]]; then
  echo "Could not determine release version." >&2
  exit 2
fi

ASSET="clipclaw-${ARCH_TAG}-${OS_TAG}.tar.gz"
URL="https://github.com/$REPO/releases/download/$VERSION/$ASSET"

mkdir -p "$INSTALL_DIR"
curl -fL "$URL" -o "$TMP_DIR/$ASSET"
tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"
install "$TMP_DIR/clipclaw" "$INSTALL_DIR/clipclaw"

echo "Installed clipclaw to $INSTALL_DIR/clipclaw"
if path_contains "$INSTALL_DIR"; then
  echo "Verify with: clipclaw --version"
else
  echo "Add this directory to your PATH: $INSTALL_DIR"
  echo "Example: export PATH=\"$INSTALL_DIR:\$PATH\""
  echo "Then verify with: clipclaw --version"
fi
