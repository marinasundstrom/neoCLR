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
    Neo.Localization.Abstractions Neo.Localization Neo.Units Neo.Web; do
    modules+=(--module "$lib/$name.dll")
done
execution=(--execution "$engine")
if [[ $engine == interpreter ]]; then
    execution+=(--instructions 1000000000)
elif [[ $engine == jit ]]; then
    python3 - "${NEOCLR:-neoclr}" <<'PYROOTS'
from pathlib import Path
import runpy
import subprocess
import sys
resolve = runpy.run_path("../../../scripts/run-native-sample.py")["reflection_roots"]
builder = runpy.run_path("../../../scripts/build-native-project.py")
_, entries, _ = builder["project_retention"](Path("ShippingQuotes.rvnproj"))
builder["resolve_project_retention"](sys.argv[1], Path("bin/neoclr/ShippingQuotes.dll"),
                                     entries, subprocess.check_call, [], resolve)
PYROOTS
    execution+=(--reflection-roots bin/neoclr/ShippingQuotes.reflection.json)
fi
"${NEOCLR:-neoclr}" run bin/neoclr/ShippingQuotes.dll "${execution[@]}" "${modules[@]}" \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" -- "${2:-5080}" "${3:-5432}"
