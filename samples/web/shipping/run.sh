#!/usr/bin/env bash
set -eu
: "${NeoClrBundleRoot:?Set NeoClrBundleRoot to a development SDK with Neo.Web and System.Data.PostgreSql}"
cd "$(dirname "$0")"
project=ShippingQuotes.rvnproj
if [[ ${1:-} == test ]]; then
    project=tests/ShippingQuoteTests.rvnproj
    shift
    if [[ ! -f "$NeoClrBundleRoot/sdk/frameworks/Neo.Testing.props" && -z ${NeoClrTestRegistry:-} ]]; then
        dotnet build ../../../tools/testing/Neo.Testing.SourceGenerator --nologo
    fi
fi
engine=${1:-interpreter}
name=$(basename "$project" .rvnproj)
output="$(dirname "$project")/bin/neoclr/$name"
lib="$NeoClrBundleRoot/lib"
"${RVNC:-rvnc}" neoclr --project "$project" --no-build-references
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
if [[ $project == tests/* && -f "$(dirname "$output")/Neo.Testing.dll" && -f "$NeoClrBundleRoot/sdk/frameworks/Neo.Testing.props" && -z ${NeoClrTestRegistry:-} ]]; then
    modules+=(--module "$(dirname "$output")/Neo.Testing.dll")
fi
execution=(--execution "$engine")
if [[ $engine == interpreter ]]; then
    execution+=(--instructions 1000000000)
elif [[ $engine == closed-jit ]]; then
    python3 - "${NEOCLR:-neoclr}" "$project" "$output.dll" <<'PYROOTS'
from pathlib import Path
import runpy
import subprocess
import sys
resolve = runpy.run_path("../../../scripts/run-native-sample.py")["reflection_roots"]
builder = runpy.run_path("../../../scripts/build-native-project.py")
_, entries, _ = builder["project_retention"](Path(sys.argv[2]))
builder["resolve_project_retention"](sys.argv[1], Path(sys.argv[3]),
                                     entries, subprocess.check_call, [], resolve)
PYROOTS
    execution+=(--reflection-roots "$output.reflection.json")
fi
if [[ $project == ShippingQuotes.rvnproj ]]; then
    set -- -- "${2:-5080}" "${3:-5432}"
else
    if [[ $# -gt 0 ]]; then shift; fi
    if [[ ${1:-} == -- ]]; then shift; fi
    set -- -- "$@"
fi
"${NEOCLR:-neoclr}" run "$output.dll" "${execution[@]}" "${modules[@]}" \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" "$@"
