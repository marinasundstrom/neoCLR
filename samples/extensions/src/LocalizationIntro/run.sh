#!/usr/bin/env bash
set -eu
: "${NeoClrBundleRoot:?Set NeoClrBundleRoot to the development SDK}"
cd "$(dirname "$0")"
engine=${1:-interpreter}
compiler=${RVNC:-rvnc}
runtime=${NEOCLR:-neoclr}
"$compiler" neoclr --project Orders/Orders.rvnproj --no-build-references
"$compiler" neoclr --project LocalizationIntro.rvnproj --no-build-references
lib="$NeoClrBundleRoot/lib"
orders=Orders/bin/neoclr/Orders.dll
modules=(--module "$orders")
for name in System.Runtime System.Data Neo.Localization.Abstractions Neo.DependencyInjection.Abstractions Neo.Localization; do
    modules+=(--module "$lib/$name.dll")
done
execution=(--execution "$engine")
if [[ $engine == closed-jit ]]; then
    python3 - "$runtime" "$orders" <<'PYROOTS'
from pathlib import Path
import runpy
import subprocess
import sys
resolve = runpy.run_path("../../../../scripts/run-native-sample.py")["reflection_roots"]
resolve(sys.argv[1], Path(sys.argv[2]), ["Examples.Orders.OrderStatus"], subprocess.check_call, enum_fields=True)
PYROOTS
    execution+=(--reflection-roots "${orders%.dll}.reflection.json")
fi
"$runtime" run bin/neoclr/LocalizationIntro.dll "${execution[@]}" "${modules[@]}" \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll"
