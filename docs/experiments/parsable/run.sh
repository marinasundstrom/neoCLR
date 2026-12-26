#!/usr/bin/env bash
# RVNC is the native-enabled rvnc.dll. Use a matching development bundle and JIT tools.
set -euo pipefail
: "${RVNC:?Set RVNC to the experiment compiler DLL}"
: "${NeoClrBundleRoot:?Set NeoClrBundleRoot to a matching development bundle}"
: "${JIT_HOST:?Set JIT_HOST to the JIT host library}"
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
core="$scratch/core"
mkdir "$core"
source_core="$root/runtime/System.Runtime/src/System.Runtime"
cp -R "$source_core"/{System,neoCLR,ownership.json,System.Runtime.rvnproj} "$core/"
cp "$here/Parsable.rvn" "$core/System/"
python3 - "$core/System/Time/Date.rvn" <<'PY'
from pathlib import Path
import sys
date = Path(sys.argv[1])
source = date.read_text()
before = "struct Date : ComparableTo<Date>"
if source.count(before) != 1:
    sys.exit("Date declaration changed; update the experimental overlay")
date.write_text(source.replace(before, "struct Date : Parsable<DateTimeParseError>, ComparableTo<Date>"))
PY
dotnet "$RVNC" neoclr --project "$core/System.Runtime.rvnproj"
cp -R "$NeoClrBundleRoot" "$scratch/bundle"
export NeoClrBundleRoot="$scratch/bundle"
lib="$NeoClrBundleRoot/lib"
cp "$core/bin/neoclr/System.Runtime.dll" "$lib/"
mkdir "$scratch/library" "$scratch/logging" "$scratch/switch-reader" "$scratch/app"
cp "$here/library/"{Reader.rvn,ConfigurationReader.rvnproj} "$scratch/library/"
cp "$here/logging/"*.rvn "$here/logging/LoggingValues.rvnproj" "$scratch/logging/"
cp "$here/switch-reader/"{ReadSwitch.rvn,LogSwitchReader.rvnproj} "$scratch/switch-reader/"
cp "$here/app/"*.rvn "$here/app/ParsableApp.rvnproj" "$scratch/app/"
dotnet "$RVNC" neoclr --project "$scratch/library/ConfigurationReader.rvnproj"
dotnet "$RVNC" neoclr --project "$scratch/logging/LoggingValues.rvnproj"
dotnet "$RVNC" neoclr --project "$scratch/switch-reader/LogSwitchReader.rvnproj"
dotnet "$RVNC" neoclr --project "$scratch/app/ParsableApp.rvnproj"
reader="$scratch/library/bin/neoclr/ConfigurationReader.dll"
args=(run "$scratch/app/bin/neoclr/ParsableApp.dll" --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" --module "$lib/System.Runtime.dll" --module "$reader" --module "$scratch/logging/bin/neoclr/LoggingValues.dll" --module "$scratch/switch-reader/bin/neoclr/LogSwitchReader.dll")
runtime=${NEOCLR:-"$root/target/release/neoclr"}
"$runtime" "${args[@]}" --execution interpreter --instructions 200000000
"$runtime" "${args[@]}" --execution jit --jit-host "$JIT_HOST" --jit-compiler "${JIT_COMPILER:-$root/target/release/neoclr-codegen}"
