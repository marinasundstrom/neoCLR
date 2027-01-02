#!/usr/bin/env bash
# Usage: bash scripts/check-shipping-editor.sh <extracted bundle or flat SDK>
set -euo pipefail
sdk=$(cd "$1" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
unset NeoClrBundleRoot RAVEN_SDK_ROOT RAVEN_LANGUAGE_SERVER_PATH
export NEOCLR_HOVER_RECEIPT="$temp/receipt"
export PATH="$sdk/bin:$PATH"
flags=(--user-data-dir "$temp/profile" --extensions-dir "$temp/extensions")
code "${flags[@]}" --install-extension "$sdk/editor/raven-vscode.vsix" --force
code "${flags[@]}" --disable-workspace-trust --wait \
    --extensionDevelopmentPath="$root/scripts/editor-tests" \
    --extensionTestsPath="$root/scripts/editor-tests/shipping-hover.cjs" \
    "$root/samples/web/shipping"
cat "$NEOCLR_HOVER_RECEIPT"
