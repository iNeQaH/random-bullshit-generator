#!/usr/bin/env bash
set -euo pipefail

APP_NAME="random-bs-gen"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

SOURCE_BIN=""
for candidate in \
    "$SCRIPT_DIR/$APP_NAME" \
    "$SCRIPT_DIR/../$APP_NAME" \
    "$SCRIPT_DIR/../target/release/$APP_NAME" \
    "$SCRIPT_DIR/target/release/$APP_NAME"; do
    if [[ -f "$candidate" ]]; then
        SOURCE_BIN="$candidate"
        break
    fi
done

if [[ -z "$SOURCE_BIN" ]]; then
    echo "Error: Could not find $APP_NAME binary. Build it first with: cargo build --release" >&2
    exit 1
fi

if [[ "${1:-}" == "--system" ]] || [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
    INSTALL_DIR="/usr/local/bin"
else
    INSTALL_DIR="${HOME}/.local/bin"
fi

mkdir -p "$INSTALL_DIR"
cp "$SOURCE_BIN" "$INSTALL_DIR/$APP_NAME"
chmod 755 "$INSTALL_DIR/$APP_NAME"

echo "Installed $APP_NAME to $INSTALL_DIR/$APP_NAME"
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo "Note: Add $INSTALL_DIR to your PATH, e.g.:"
    echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
fi
echo "Run '$APP_NAME --help' to get started."
