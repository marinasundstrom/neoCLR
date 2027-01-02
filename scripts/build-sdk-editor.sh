#!/usr/bin/env bash
# Build the VSIX and its portable native-metadata server from the compiler checkout.
set -euo pipefail
raven=$(cd "$1" && pwd)
revision=$2
compiler=$(cd "$(dirname "$4")" && pwd)/$(basename "$4")
test -f "$compiler"
output=$(mkdir -p "$3" && cd "$3" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
test "$(git -C "$raven" rev-parse HEAD)" = "$revision"
git -C "$raven" diff --quiet HEAD -- src
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
git -C "$raven" archive "$revision" src/Raven.VSCode | tar -xf - -C "$temp"
cd "$temp/src/Raven.VSCode"
dotnet publish "$raven/src/Raven.LanguageServer/Raven.LanguageServer.csproj" \
    -c Release -f net10.0 --self-contained false -p:UseAppHost=false \
    -p:RavenCompilerHost="$compiler" -p:UseRavenCoreReference=false -p:WarningLevel=0 \
    -p:NeoClrMetadataProject="$root/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" \
    -p:CustomAfterMicrosoftCommonTargets="$root/tools/editor/LanguageServer.targets" -o "$PWD/server"
npm ci
npm run package:extension
version=$(node -p "require('./package.json').version")
npx --no-install vsce package "$version-neoclr.${revision:0:12}.$(git -C "$root" rev-parse --short HEAD)" \
    --no-update-package-json --no-dependencies --out "$output/raven-vscode.vsix"
printf '%s\n' "$revision" > "$output/raven-revision"
