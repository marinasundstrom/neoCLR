#!/usr/bin/env bash
# Usage: bash scripts/check-shipping-editor.sh <extracted bundle or flat SDK> [competing SDK on PATH]
set -euo pipefail
sdk=$(cd "$1" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
temp=$(mktemp -d)
cleanup() {
    if [[ ! -s "$temp/receipt" ]]; then
        find "$temp/profile" -type f \( -name '*Raven.log' -o -name 'raven-lsp.log' \) -exec tail -n 350 {} \; >&2
    fi
    rm -rf "$temp"
}
trap cleanup EXIT
unset NeoClrBundleRoot RAVEN_SDK_ROOT RAVEN_LANGUAGE_SERVER_PATH
native_path() {
    if command -v cygpath >/dev/null; then cygpath -aw "$1"; else printf '%s\n' "$1"; fi
}
export NEOCLR_HOVER_RECEIPT="$(native_path "$temp/receipt")"
export NEO_CLI_HOME="$(native_path "$temp/config")"
if [[ -n ${2:-} ]]; then
    competing=$(cd "$2" && pwd)
    export PATH="$competing/bin:$PATH"
    neo sdk use "$(native_path "$sdk")"
    neo sdk info
else
    export PATH="$sdk/bin:$PATH"
fi
flags=(--user-data-dir "$temp/profile" --extensions-dir "$temp/extensions")
code "${flags[@]}" --install-extension "$sdk/editor/raven-vscode.vsix" --force
cd "$root/samples/web/shipping"
code "${flags[@]}" --verbose --disable-workspace-trust --wait \
    --extensionDevelopmentPath="$root/scripts/editor-tests" \
    --extensionTestsPath="$root/scripts/editor-tests/shipping-hover.cjs" \
    .
for ((i=0; i<5; i++)); do [[ -f "$temp/receipt" ]] && break; sleep 1; done
cat "$temp/receipt"
