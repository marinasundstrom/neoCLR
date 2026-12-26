# Inherited record copies

[Main.rvn](Main.rvn) starts with `Measured(3, 17)`. The emitted types declare one field each. `Reading` owns `Station`, and `Measured` owns `Value`.

The first `with` updates `Station` through a `Reading` parameter. The test requires a distinct `Measured(8, 17)`. The second updates `Value` on that copy and requires another distinct instance, `Measured(8, 29)`. After both updates the test reads the original and the first copy again.

| Raven compiler | neoCLR interpreter | neoCLR JIT |
| --- | --- | --- |
| Bootstrap `6f03c05c6` | Passed | Passed |
| Main `1e1d3c9a4` (baseline) | Lost subtype on first copy | Lost subtype on first copy |
| Main [`a45376f6a`](https://github.com/marinasundstrom/raven/commit/a45376f6a) | Passed | Passed |

Both passing images call `Reading.<Clone>$` virtually before setting `Station`. The earlier main image directly constructed `Reading` with its copy constructor. The same subtype assertion detects that difference on either engine.

## Reproduce

From this directory, set `NeoClrBundleRoot` to the matching development bundle and `RVNC` to the Raven compiler DLL. These commands use the macOS ARM64 JIT host and a code generator containing neoCLR fix `679b34afc`.

```sh
set -eu
export NeoClrBundleRoot
dotnet "$RVNC" neoclr --project RecordCopies.rvnproj
lib="$NeoClrBundleRoot/lib"
bin="$NeoClrBundleRoot/bin"
run_copy() {
    "$bin/neoclr" run bin/neoclr/RecordCopies.dll \
        --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" \
        --module "$lib/System.Runtime.dll" "$@"
}
run_copy --execution interpreter
run_copy --execution jit --jit-compiler "$bin/neoclr-codegen" --jit-host "$bin/neoclr-jit-host.dylib"
```

A passing run prints `Record copies preserved subtype, inherited state and original values`.
