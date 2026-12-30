#!/usr/bin/env bash
set -euo pipefail

APP_NAME="random-bs-gen"
REMOVED=0

for target in "/usr/local/bin/$APP_NAME" "${HOME}/.local/bin/$APP_NAME"; do
    if [[ -f "$target" ]]; then
        if rm -f "$target" 2>/dev/null; then
            echo "Removed $target"
            REMOVED=1
        else
            echo "Skipping $target (try running with sudo)" >&2
        fi
    fi
done

if [[ "$REMOVED" -eq 0 ]]; then
    echo "$APP_NAME was not found in /usr/local/bin or ~/.local/bin."
fi
