# Floating comparison branches — 2026-11-14

Author-directed metadata slice on neoCLR and Raven unified main. Uses standard CLI
Single/Double signatures, ldc.r4/ldc.r8 and ordered/unordered comparison branches.
The author reaffirmed .NET instructions/semantics as the default; no new semantic
divergence was introduced. Runtime Contract settings and Raven lowering are unchanged.

## Results

- Raven `FloatingBranches.rvn`: eight operand pairs × Single/Double × native/extended
  = **32 invocations per engine**, testing **192 comparisons per engine**. Interpreter
  and native arm64 passed. Cases cover NaN in either/both operands, signed zero,
  infinities, equality and ordered finite values. Each call traverses float locals
  and forwarding calls/returns (`runtime.log`, `native.log`).
- Actual persisted Raven bodies decode to comparison branches; C# snapshots preserve
  bytes exactly (`runtime.log`, `report.log`).
- Decoder: 16 tests passed, including exact NaN payload/signed-zero/infinity constant
  bits and truncated operands. Flow: six tests passed, including 120 direct floating
  branch cases (ten predicates × two widths × Single/Double × three operand pairs),
  mixed F storage acceptance, integer/F rejection and 100 signed/unsigned cases.
- Existing unsigned Raven regression: 72 interpreter cases and UInt32 declaration
  checks passed (`runtime.log`). Existing signed cases are in the direct matrix.
- C# tests pass all ten floating mappings for Single and Double, byte snapshots,
  ordinary .NET execution, mixed Single/Double stack acceptance, and the existing
  floating authoring suite (`metadata.log`). Ten integer mappings, label barriers
  and invalid labels still pass (`integer-authoring.log`).
- Compiler build and API fingerprint check passed. Existing Rust dead-code warnings
  remain. No website build or unrelated full-suite run.

## Reproduction

Use local .NET SDK plus Xcode SDK/toolchain for Rust native linking. Commands run
from neoCLR; emission needs fresh output paths. Remove only named generated files.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-floating-branches-20261114/compiler
dotnet target/cli-floating-branches-20261114/compiler/rvnc.dll neoclr --extended-cli --library -o tests/fixtures/cli-floating-branches/Branches.dll samples/metadata-forwarding/FloatingBranches.rvn
dotnet target/cli-unsigned-branches-20261114/compiler/rvnc.dll neoclr --library -o tests/fixtures/cli-floating-branches/native/Branches.dll samples/metadata-forwarding/FloatingBranches.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --floating-branches
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-branches target/cli-floating-branches-20261114/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --comparison-branch-report tests/fixtures/cli-floating-branches/Branches.dll tests/fixtures/cli-floating-branches/bodies.json
cargo test --test cil --test cli_branch_flow --test cli_floating_branches --test cli_unsigned_branches
cargo test -p neoclr-codegen --test linking raven_floating_branches
python3 scripts/build-api-docs.py --check
```

The native baseline uses the preceding compiler. Both use host-primitive bootstrap
without explicit core selection. No porting-branch merge or broad source-core
qualification is claimed. `provenance.json` records revisions and source/binary hashes.

## Contract and limits

Single/Double keep distinct declaration/storage identity and share CLI F, represented
by existing binary64 runtime stack behavior. C# validation now follows this category.
Typed fusion is essential: floating clt + brfalse means bge.un, while clt.un + brfalse
means bge; cgt/ble follow the same distinction. Integer mappings remain unchanged.
Only reachable validated operand types permit fusion; labels stop it.

Rust decoder clients must handle Float32(u32)/Float64(u64) literal variants. Existing
unsigned predicate names also denote unordered floats. Reference comparisons,
switch, EH and broader floating arithmetic/conversion admission remain gaps. Scalar
union alternatives and ordinary global-only importing are unchanged. Exact encoded
constant bits are retained; NaN payload propagation through execution is not newly
guaranteed. No performance improvement is claimed.
