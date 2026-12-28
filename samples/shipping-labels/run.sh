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
if [[ $engine == interpreter ]]; then execution+=(--instructions 1000000000); fi
"$runtime" run ShippingLabels/bin/neoclr/ShippingLabels.dll "${execution[@]}" \
    "${modules[@]}" --module Parcel.Units/bin/neoclr/Parcel.Units.dll \
    --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" -- --check
