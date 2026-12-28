#!/usr/bin/env bash
set -eu
: "${NeoClrBundleRoot:?Set NeoClrBundleRoot to a development SDK with Neo.Humanizer}"
cd "$(dirname "$0")"
engine=${1:-interpreter}
"${RVNC:-rvnc}" neoclr --project NumberWords.rvnproj --no-build-references
lib="$NeoClrBundleRoot/lib"
modules=()
for name in System.Runtime System.Data Neo.Localization.Abstractions Neo.DependencyInjection.Abstractions Neo.Localization Neo.Humanizer; do
    modules+=(--module "$lib/$name.dll")
done
execution=(--execution "$engine")
if [[ $engine == interpreter ]]; then
    execution+=(--instructions 1000000000)
fi
"${NEOCLR:-neoclr}" run bin/neoclr/NumberWords.dll "${execution[@]}" "${modules[@]}" \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll"
