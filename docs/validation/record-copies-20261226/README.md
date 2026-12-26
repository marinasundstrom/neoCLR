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

### Base in the library, derived record in the app

[BaseReadings.rvnproj](BaseLibrary/BaseReadings.rvnproj) exports only `Reading`.
[DerivedApp.rvnproj](DerivedApp/DerivedApp.rvnproj) imports that DLL, declares
`Measured` and runs the same assertions. This layout requires both a virtual
override of an imported slot and a call to an imported protected copy constructor.
Before the fix, the native compilers rejected the derived constructor with
`NEOMETA001: direct base constructor unavailable`.

The split hierarchy passes on the neoCLR interpreter and JIT with
[Raven main](https://github.com/marinasundstrom/raven/commit/9a8d9fa13)
and [Raven bootstrap](https://github.com/marinasundstrom/raven/commit/6085a77d2).
Each compiler also has a .NET execution test that checks the base and derived
copy constructors' visibility and the override's base definition.

### Separate files in the same assembly

Both `RecordCopies.rvnproj` and `Library/Readings.rvnproj` compile
[Reading.rvn](BaseLibrary/Reading.rvn) and [Measured.rvn](DerivedApp/Measured.rvn)
as separate source files in one assembly. Bootstrap `6085a77d2` could synthesize
a second backing field for `Station` when binding the derived file first.
The interpreter and JIT rejected that hierarchy. With [Raven bootstrap
`d86cce7c2`](https://github.com/marinasundstrom/raven/commit/d86cce7c2),
both the standalone program and the library consumer pass on both engines.
The compiler regression checks both file orders and verifies that `Reading`
owns `Station` and `Measured` declares just one instance field.

### Three levels in separate files

[ThreeLevels](ThreeLevels/ThreeLevels.rvnproj) gives each record one value.
`Reading` owns `Station`, `CalibratedReading` adds `Offset`, and `SampledReading`
adds `Sample`. The [test](ThreeLevels/Main.rvn) copies `SampledReading(3, 17, 41)`
through a `Reading` parameter using `with { }`, then uses a second root-typed
`with` to change `Station` to 8. Both results must be fresh leaf instances.
The test checks all three values on the updated leaf and on both earlier instances.

The standalone fixture passed on the neoCLR interpreter and macOS ARM64 JIT with
[Raven main](https://github.com/marinasundstrom/raven/commit/d051acbc2) and
[Raven bootstrap](https://github.com/marinasundstrom/raven/commit/d86cce7c2).

### Three levels in separate assemblies

[BaseReadings](BaseLibrary/BaseReadings.rvnproj) declares `Reading`.
[CalibratedReadings](MiddleLibrary/CalibratedReadings.rvnproj) imports that
library and declares `CalibratedReading`. [LeafApp](LeafApp/LeafApp.rvnproj)
references both DLLs and compiles only `SampledReading` and the shared
[test](ThreeLevels/Main.rvn). Both root-typed `with` expressions run in the app.
The three-assembly build passed on the interpreter and macOS ARM64 JIT with
Raven main `d051acbc2` and bootstrap `d86cce7c2`.

### Generic root across three assemblies

The [root library](GenericRoot/BaseLibrary/Reading.rvn) declares
`Reading<T>(Station: T)`. The [middle library](GenericRoot/MiddleLibrary/CalibratedReading.rvn)
derives from `Reading<int>`, and the [app](GenericRoot/LeafApp/Main.rvn) owns
the leaf. Both copy helpers accept and return `Reading<int>`. An empty `with`
must return a fresh `SampledReading(3, 17, 41)`. Updating `Station` through the
same constructed type must return `SampledReading(8, 17, 41)` and preserve both
earlier instances. Both assertions passed on the neoCLR interpreter and macOS
ARM64 JIT with Raven main `d051acbc2` and bootstrap `d86cce7c2`.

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

dotnet "$RVNC" neoclr --project ThreeLevels/ThreeLevels.rvnproj
check_both_engines ThreeLevels/bin/neoclr/ThreeLevels.dll

dotnet "$RVNC" neoclr --project Library/Readings.rvnproj
dotnet "$RVNC" neoclr --project Consumer/Consumer.rvnproj
check_both_engines Consumer/bin/neoclr/Consumer.dll --module Library/bin/neoclr/Readings.dll

dotnet "$RVNC" neoclr --project BaseLibrary/BaseReadings.rvnproj
dotnet "$RVNC" neoclr --project DerivedApp/DerivedApp.rvnproj
check_both_engines DerivedApp/bin/neoclr/DerivedApp.dll --module BaseLibrary/bin/neoclr/BaseReadings.dll

dotnet "$RVNC" neoclr --project MiddleLibrary/CalibratedReadings.rvnproj
dotnet "$RVNC" neoclr --project LeafApp/LeafApp.rvnproj
check_both_engines LeafApp/bin/neoclr/LeafApp.dll \
    --module BaseLibrary/bin/neoclr/BaseReadings.dll \
    --module MiddleLibrary/bin/neoclr/CalibratedReadings.dll

dotnet "$RVNC" neoclr --project GenericRoot/BaseLibrary/BaseReadings.rvnproj
dotnet "$RVNC" neoclr --project GenericRoot/MiddleLibrary/CalibratedReadings.rvnproj
dotnet "$RVNC" neoclr --project GenericRoot/LeafApp/LeafApp.rvnproj
check_both_engines GenericRoot/LeafApp/bin/neoclr/LeafApp.dll \
    --module GenericRoot/BaseLibrary/bin/neoclr/BaseReadings.dll \
    --module GenericRoot/MiddleLibrary/bin/neoclr/CalibratedReadings.dll
```

The generic-root fixture prints `Constructed root copies preserved all three record levels`. The non-generic three-level fixture prints `Root-typed copies preserved all three record levels`. The two-level fixtures print `Record copies preserved subtype, inherited state and original values`.
