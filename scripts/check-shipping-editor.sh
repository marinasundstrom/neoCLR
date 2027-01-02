#!/usr/bin/env bash
# Usage: bash scripts/check-shipping-editor.sh <extracted bundle or flat SDK> [competing SDK on PATH]
set -euo pipefail
sdk=$(cd "$1" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
unset NeoClrBundleRoot RAVEN_SDK_ROOT RAVEN_LANGUAGE_SERVER_PATH
native_path() {
    if command -v cygpath >/dev/null; then cygpath -aw "$1"; else printf '%s\n' "$1"; fi
}
unset NEOCLR_TOML_EDITOR_PROBE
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
check_folder() {
    local folder=$1 probe=$2
    export NEOCLR_HOVER_RECEIPT="$(native_path "$temp/$probe-receipt")"
    code "${flags[@]}" --verbose --disable-workspace-trust --wait \
        --extensionDevelopmentPath="$root/scripts/editor-tests" \
        --extensionTestsPath="$root/scripts/editor-tests/shipping-hover.cjs" \
        "$folder"
    for ((i=0; i<90; i++)); do [[ -f "$temp/$probe-receipt" ]] && break; sleep 1; done
    cat "$temp/$probe-receipt"
}
check_folder "$root/samples/web/shipping" shipping

# Verify the generated app in the editor before compilation can create intermediates.
mkdir "$temp/Starter"
cd "$temp/Starter"
"$sdk/bin/neo" init --tests
test -f raven.toml && test -f test/GreetingTests.rvn
test -z "$(find . -name '*.rvnproj' -print)"
export NEOCLR_TOML_EDITOR_PROBE=1
check_folder "$PWD" toml
"$sdk/bin/neo" build
test -s bin/neoclr/Starter.dll
"$sdk/bin/neo" run | tee "$temp/run.log"
grep -Fxq 'Hello, Neo!' <(tr -d '\r' < "$temp/run.log")
"$sdk/bin/neo" test | tee "$temp/test.log"
grep -Fxq 'Tests: 1, passed: 1, failed: 0, skipped: 0' <(tr -d '\r' < "$temp/test.log")
