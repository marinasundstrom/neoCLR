#!/usr/bin/env bash
# Open clean copies of both reference layouts in the real VS Code extension host.
set -euo pipefail
sdk=$(cd "$1" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
unset NeoClrBundleRoot RAVEN_SDK_ROOT RAVEN_LANGUAGE_SERVER_PATH
cli=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
mkdir "$temp/bin"
ln -s "$cli" "$temp/bin/neo"
export NEO_CLI_HOME="$temp/config"
export PATH="$temp/bin:$sdk/bin:$PATH"
neo sdk use "$sdk"
flags=(--user-data-dir "$temp/profile" --extensions-dir "$temp/extensions")
code "${flags[@]}" --install-extension "$sdk/editor/raven-vscode.vsix" --force
for name in parcel-count parcel-solution; do
  mkdir "$temp/$name"
  (cd "$root/samples/cli/$name" && tar --exclude=artifacts --exclude=bin --exclude=obj -cf - .) |
    tar -xf - -C "$temp/$name"
  export NEOCLR_HOVER_RECEIPT="$temp/$name.json"
  code "${flags[@]}" --disable-workspace-trust --wait \
    --extensionDevelopmentPath="$root/scripts/editor-tests" \
    --extensionTestsPath="$root/scripts/editor-tests/project-layout.cjs" "$temp/$name"
  cat "$NEOCLR_HOVER_RECEIPT"
  python3 - "$NEOCLR_HOVER_RECEIPT" <<'PYTHON'
import json, sys
receipt = json.load(open(sys.argv[1]))
if not receipt["results"] or any(not row["resolved"] or row["errors"] for row in receipt["results"]):
    raise SystemExit("Editor validation failed")
PYTHON
done
