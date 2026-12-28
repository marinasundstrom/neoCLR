#!/usr/bin/env bash
set -eu
: "${NeoClrBundleRoot:?Set NeoClrBundleRoot to a development SDK with Neo.Units}"
cd "$(dirname "$0")"
engine=${1:-interpreter}
compiler=${RVNC:-rvnc}
runtime=${NEOCLR:-neoclr}
"$compiler" neoclr --project Parcel.Units/Parcel.Units.rvnproj --no-build-references
"$compiler" neoclr --project ShippingLabels/ShippingLabels.rvnproj --no-build-references
lib="$NeoClrBundleRoot/lib"
modules=()
for name in System.Runtime System.Data Neo.Localization.Abstractions Neo.DependencyInjection.Abstractions Neo.Localization Neo.Units; do
    modules+=(--module "$lib/$name.dll")
done
execution=(--execution "$engine")
app=ShippingLabels/bin/neoclr/ShippingLabels.dll
if [[ $engine == interpreter ]]; then
    execution+=(--instructions 1000000000)
elif [[ $engine == jit ]]; then
    python3 - "$runtime" "$app" <<'PYROOTS'
from pathlib import Path
import runpy
import subprocess
import sys

resolve = runpy.run_path("../../scripts/run-native-sample.py")["reflection_roots"]
resolve(sys.argv[1], Path(sys.argv[2]), ["Shipment"], subprocess.check_call, json_mapping=True)
PYROOTS
    execution+=(--reflection-roots "${app%.dll}.reflection.json")
fi
"$runtime" run "$app" "${execution[@]}" \
    "${modules[@]}" --module Parcel.Units/bin/neoclr/Parcel.Units.dll \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" -- --check
