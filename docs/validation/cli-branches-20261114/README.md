# Extended CLI branches — 2026-11-14

Author-directed metadata slice on neoCLR and Raven unified main. Raven source
semantics, Runtime Contract settings and default native output remain unchanged.
Standard CLI signed relative branch operands require no new #Nex data. The nominal
reader verifies reachable typed flow and definite assignment before lowering into
existing runtime branches. Declaration snapshots preserve the original bytes.

## Results

- Raven `Branches.rvn`: 24 inputs in each of native and extended persistence formats,
  executed in interpreter and native arm64 (48 cases per engine). Covers conditionals,
  early returns, loops, break/continue, and short-circuit skipped/taken division faults.
- Decoder: 14 tests, including signed short/long offsets and invalid destinations.
- Flow: 4 tests covering joins, assignment, initialization, dead bytes, invalid tokens,
  maxstack, fallthrough, infinite loop, and C# writer fixups/round-trip execution.
- Existing Boolean and scalar metadata regression: 14 tests passed; nominal classes/
  structs, extended locals/tuples and unions: 12 tests passed.
- C# branch authoring checks and Raven extended probe passed. The latter retains
  atomic unsupported-profile rejection using Int64 signatures.
- API documentation fingerprint check passed. No guest API selection changed;
  host APIs are documented in the manual metadata reference. No website build.

`runtime.log` contains the initial two flow tests; `flow.log` qualifies all four
against final regenerated C# fixtures. `native.log` is the final passing native run.
Compiler builds passed. Formatting reported workspace-loading warnings; this is
not a compiler or runtime qualification claim.

## Reproduction

Use the local .NET 10 SDK and Xcode SDK/toolchain for native Rust linking.
Build Raven.Compiler with the matching metadata project override:

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-branches-20261114/compiler
dotnet target/cli-branches-20261114/compiler/rvnc.dll neoclr --extended-cli --library -o tests/fixtures/cli-branches/Branches.dll samples/metadata-forwarding/Branches.rvn
dotnet target/cli-boolean-stack-20261114/compiler/rvnc.dll neoclr --library -o tests/fixtures/cli-branches/native/Branches.dll samples/metadata-forwarding/Branches.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-branches tests/fixtures/cli-branches
cargo test --test cil --test cli_branch_flow --test cli_branches --test cli_booleans --test cli_metadata
cargo test --test cli_nominal --test cli_extended_locals --test cli_union
cargo test -p neoclr-codegen --test linking raven_branches
python3 scripts/build-api-docs.py --check
```

Raven emission requires fresh output paths; remove only these generated outputs
before regeneration. The native baseline compiler is from the preceding Boolean
slice; hashes and parent revisions are in `provenance.json`. The source uses the
self-contained host-primitive bootstrap, without an explicit core library.

Build `../Raven/tools/NeoClrMetadataProbe/NeoClrMetadataProbe.csproj` with the same
metadata override into `target/cli-branches-20261114/probe`, then run:

```sh
dotnet target/cli-branches-20261114/probe/NeoClrMetadataProbe.dll --extended-cli target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll tests/fixtures/cli-authoritative/tuple-library.dll samples/metadata-forwarding/Forward.rvn target/cli-branches-20261114/probe-output
```

## Limits

Direct comparison branches, switch, exception flow, reference/native-int branch
conditions and broader type/body support remain gaps. The ordinary global-only
scalar loader is still straight-line. No type-system or metadata table change,
porting-branch integration or broad source-core qualification is claimed.
Unreachable instructions receive framing/token/slot validation but are omitted
from execution lowering. Flow state and analysis work each have a 1,048,576-slot
budget in addition to the existing 64 KiB method-body limit.
