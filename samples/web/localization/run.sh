#!/usr/bin/env bash
set -eu
: "${NeoClrBundleRoot:?Set NeoClrBundleRoot to a development SDK with Neo.Web and Neo.Humanizer}"
cd "$(dirname "$0")"
engine=${1:-interpreter}
lib="$NeoClrBundleRoot/lib"
"${RVNC:-rvnc}" neoclr --project WebLocalization.rvnproj --no-build-references
modules=()
for name in System.Runtime System.Data System.Networking System.Web \
    Neo.DependencyInjection.Abstractions Neo.DependencyInjection \
    Neo.Configuration.Abstractions Neo.Configuration Neo.Configuration.Json \
    Neo.Configuration.Toml Neo.Configuration.EnvironmentVariables \
    Neo.Options.Abstractions Neo.Options Neo.Options.Configuration \
    Neo.Logging.Abstractions Neo.Logging Neo.Logging.Configuration \
    Neo.Localization.Abstractions Neo.Localization Neo.Humanizer Neo.Web; do
    modules+=(--module "$lib/$name.dll")
done
execution=(--execution "$engine")
if [[ $engine == interpreter ]]; then
    execution+=(--instructions 1000000000)
elif [[ $engine == closed-jit ]]; then
    python3 - "${NEOCLR:-neoclr}" <<'PYROOTS'
from pathlib import Path
import runpy
import subprocess
import sys
resolve = runpy.run_path("../../../scripts/run-native-sample.py")["reflection_roots"]
builder = runpy.run_path("../../../scripts/build-native-project.py")
_, entries, _ = builder["project_retention"](Path("WebLocalization.rvnproj"))
builder["resolve_project_retention"](sys.argv[1], Path("bin/neoclr/WebLocalization.dll"),
                                     entries, subprocess.check_call, [], resolve)
PYROOTS
    execution+=(--reflection-roots bin/neoclr/WebLocalization.reflection.json)
fi
"${NEOCLR:-neoclr}" run bin/neoclr/WebLocalization.dll "${execution[@]}" "${modules[@]}" \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll"
