# Reference comparison branches — 2026-11-14

Author-directed bounded metadata slice, following .NET identity/null semantics.
No runtime opcode, signature extension or #Nex flag is added. Existing ref.eq and
ref.isnull provide execution; ordinary CLI persists beq/bne.un/ceq and ldnull.

## Results

- Raven sample: same allocation, distinct equal-content arrays, both null and
  either-null, using Same/Different/IsNull. **30 cases per neoCLR engine** across
  native/extended output passed (`runtime.log`, `native.log`). Native uses the
  existing reference-arena profile and explicit seed/core test foundation from
  `tests/support/cli_nominal.rs`, via `extended_reference_host`.
- The same Raven source compiled and executed on .NET: **15 cases passed**
  (`dotnet-compile.log`, `dotnet.log`). No overload or .NET binding changes.
- Direct CIL: 53 positive executions cover short/long equality branches, ceq,
  null on either side, cgt.un against literal null, reference/null conditionals,
  dup/pop and both-null. Four negative cases reject object ordering, mixed
  integer/reference operands, general object cgt.un, and literal-null returns.
- C# authoring: .NET identity baseline, reference beq encoding and exact snapshot
  round-trip passed (`metadata.log`).
- Decoder 17 tests and previous branch-flow six tests passed in
  `initial-regression.log`. That run also exposed an undersized maxstack in the
  new mutation fixture. The fixture now explicitly sets maxstack=2; both reference
  tests pass in final `runtime.log`. This was test setup, not relaxed verification.
- Existing floating authoring/.NET execution regression passed (`floating-authoring.log`).
- Compiler builds, targeted formatting and API fingerprint checks passed. Existing
  Rust dead-code warnings remain. No website build or unrelated full suite.

## Scope and compiler ownership

Before this change, the neoCLR backend rejected Raven array ==/!= (`before.log`).
A default-off `AllowsArrayReferenceEquality` capability now explicitly enables
that existing source behavior for neoCLR. Bound operator methods and unsupported
operand types are excluded; ordinary .NET emission and overloaded equality remain
unchanged. The metadata verifier recognizes object Ceq and selects native ref.eq.
Both artifacts use the updated compiler, rather than claiming an unavailable old
native baseline. Runtime Contract configuration is unchanged. Work is on unified
main using the host-primitive bootstrap; no porting-branch merge or broad source-core
qualification is claimed. Class/interface source equality is a deferred candidate.

The final compiler rebuild moves the optional capability argument to the end of
its internal constructor to preserve positional-call compatibility. The tested
neoCLR opt-in is named; lowering and metadata behavior are unchanged.

## Reproduction

From neoCLR, use local .NET SDK and Xcode SDK/toolchain for native Rust linking.
Raven emission needs fresh outputs; remove only the generated paths below.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-reference-branches-20261114/compiler
dotnet target/cli-reference-branches-20261114/compiler/rvnc.dll neoclr --extended-cli --library -o tests/fixtures/cli-reference-branches/Branches.dll samples/metadata-forwarding/ReferenceBranches.rvn
dotnet target/cli-reference-branches-20261114/compiler/rvnc.dll neoclr --library -o tests/fixtures/cli-reference-branches/native/Branches.dll samples/metadata-forwarding/ReferenceBranches.rvn
dotnet target/cli-reference-branches-20261114/compiler/rvnc.dll --output-type classlib -o target/cli-reference-branches-20261114/ReferenceDotNet.dll samples/metadata-forwarding/ReferenceBranches.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --reference-dotnet target/cli-reference-branches-20261114/ReferenceDotNet.dll
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --reference-branches tests/fixtures/cli-reference-branches
cargo test --test cli_reference_branches --test cil --test cli_branch_flow
cargo test -p neoclr-codegen --test linking raven_reference_branches
python3 scripts/build-api-docs.py --check
```

## Limits

Literal ldnull is folded only for comparison/testing/dup/pop. General literal-null
storage, calls, returns and reference/null joins require future contextual typing.
Existing typed null references remain valid in supported signatures and storage.
Only cgt.un with literal-null RHS is admitted for O; other O ordering branches
reject as required by CLI, and general O cgt.un remains an explicit profile gap.
Managed pointers and structural value unions are excluded. Switch/EH and broader
reference bodies remain gaps, not alternative semantics. Decoder clients must
handle the new LoadNull variant. No performance improvement is claimed.
