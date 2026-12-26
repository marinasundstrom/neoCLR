# Inherited record copies

[Main.rvn](Main.rvn) starts with `Measured(3, 17)`. The emitted types declare one field each. `Reading` owns `Station`, and `Measured` owns `Value`.

The first `with` updates `Station` through a `Reading` parameter. The test requires a distinct `Measured(8, 17)`. The second updates `Value` on that copy and requires another distinct instance, `Measured(8, 29)`. After both updates the test reads the original and the first copy again.

| Raven compiler | neoCLR interpreter | neoCLR JIT |
| --- | --- | --- |
| Bootstrap `6f03c05c6` | Passed | Passed |
| Main `1e1d3c9a4` (baseline) | Lost subtype on first copy | Lost subtype on first copy |
| Main [`a45376f6a`](https://github.com/marinasundstrom/raven/commit/a45376f6a) | Passed | Passed |

Both passing images call `Reading.<Clone>$` virtually before setting `Station`. The earlier main image directly constructed `Reading` with its copy constructor. The same subtype assertion detects that difference on either engine.

## Separate assemblies

[Readings.rvnproj](Library/Readings.rvnproj) builds the public record hierarchy into `Readings.dll`. [Consumer.rvnproj](Consumer/Consumer.rvnproj) compiles the same assertions against that DLL. Both `with` expressions live in the consumer, so their binding depends on the public metadata exported by the library.

The split fixture passed on the interpreter and JIT with both Raven main `a45376f6a` and bootstrap `6f03c05c6`. Disassembly of the main-track consumer showed a reference to `Readings`, a virtual clone call in `Move`, and both record definitions in the library alone.

## Reproduce

From this directory, set `NeoClrBundleRoot` to the matching development bundle and `RVNC` to the Raven compiler DLL. These commands use the macOS ARM64 JIT host and a code generator containing neoCLR fix `679b34afc`.

```sh
set -eu
export NeoClrBundleRoot
lib="$NeoClrBundleRoot/lib"
bin="$NeoClrBundleRoot/bin"
run_copy() {
    app=$1
    shift
    "$bin/neoclr" run "$app" \
        --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" \
        --module "$lib/System.Runtime.dll" "$@"
}
check_both_engines() {
    run_copy "$@" --execution interpreter
    run_copy "$@" --execution jit --jit-compiler "$bin/neoclr-codegen" --jit-host "$bin/neoclr-jit-host.dylib"
}

dotnet "$RVNC" neoclr --project RecordCopies.rvnproj
check_both_engines bin/neoclr/RecordCopies.dll

dotnet "$RVNC" neoclr --project Library/Readings.rvnproj
dotnet "$RVNC" neoclr --project Consumer/Consumer.rvnproj
check_both_engines Consumer/bin/neoclr/Consumer.dll --module Library/bin/neoclr/Readings.dll
```

A passing run prints `Record copies preserved subtype, inherited state and original values`.
