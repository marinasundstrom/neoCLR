#!/bin/sh
# Exercise only the installed archive in a fresh directory, with a .NET 10 SDK.
set -eu
archive=$(realpath "${1:?pass the Linux x64 SDK tar.gz}")
[ "$(uname -sm)" = "Linux x86_64" ]
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
tar -xzf "$archive"
export NeoClrBundleRoot="$PWD/neoclr-linux-x64"
export PATH="$NeoClrBundleRoot/bin:$NeoClrBundleRoot/sdk/bin:$PATH"
if [ -d "$NeoClrBundleRoot/sdk/frameworks" ]; then
    python3 "$NeoClrBundleRoot/sdk/frameworks/verify-framework-sdk.py" "$NeoClrBundleRoot"
fi
cp -R "$NeoClrBundleRoot/samples/cli-arguments" app
rvnc neoclr --project "$PWD/app/Echo.rvnproj" --no-build-references
cp app/bin/neoclr/Echo.dll .
rm -rf app
set -- 'two words' '' 'café' --interpreter -- --gc
printf '%s\n' "$@" > expected
neoclr run Echo.dll -- "$@" > actual 2> stderr
cmp expected actual
test ! -s stderr
neoclr run --interpreter Echo.dll -- "$@" > interpreted 2> stderr
cmp expected interpreted
test ! -s stderr
NEOCLR_DEMAND_TRACE=1 neoclr run Echo.dll -- "$@" > traced 2> trace
cmp expected traced
grep -F 'MANAGED_ENTRY first native continuation returned' trace
printf '%s\n' 'Default Linux x64 JIT preserved all six arguments.'
