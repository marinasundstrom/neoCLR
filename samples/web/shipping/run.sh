#!/usr/bin/env bash
set -eu
: "${NeoClrBundleRoot:?Set NeoClrBundleRoot to a development SDK with Neo.Web and System.Data.PostgreSql}"
cd "$(dirname "$0")"
engine=${1:-interpreter}
lib="$NeoClrBundleRoot/lib"
"${RVNC:-rvnc}" neoclr --project ShippingQuotes.rvnproj --no-build-references
modules=()
for name in System.Runtime System.Data System.Data.PostgreSql System.Networking System.Web \
    Neo.DependencyInjection.Abstractions Neo.DependencyInjection \
    Neo.Configuration.Abstractions Neo.Configuration Neo.Configuration.Json \
    Neo.Configuration.Toml Neo.Configuration.EnvironmentVariables \
    Neo.Options.Abstractions Neo.Options Neo.Options.Configuration \
    Neo.Logging.Abstractions Neo.Logging Neo.Logging.Configuration \
    Neo.Localization.Abstractions Neo.Localization Neo.Web; do
    modules+=(--module "$lib/$name.dll")
done
execution=(--execution "$engine")
if [[ $engine == interpreter ]]; then
    execution+=(--instructions 1000000000)
elif [[ $engine == jit ]]; then
    execution+=(--reflection-roots reflection.json)
fi
"${NEOCLR:-neoclr}" run bin/neoclr/ShippingQuotes.dll "${execution[@]}" "${modules[@]}" \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" -- "${2:-5080}" "${3:-5432}"
