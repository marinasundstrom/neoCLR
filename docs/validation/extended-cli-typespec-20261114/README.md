# Structural TypeSpec validation — 2026-11-14

Standard TypeSpec table 0x1B and ldtoken 0xD0 now reuse the extended tuple/union/
intersection grammar. The runtime lowers tokens to existing Types/handles; C#
exposes immutable token/signature views. No structural identity, inheritance or
Raven language semantics change. Other TypeSpec uses and arrays remain pending.

## Focused persistence checks

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-typespecs /tmp/typespec-final
cargo test --test cli_typespec --test cil
cargo test --test cli_extended --test cli_intersection --test cli_union
cargo test -p neoclr-codegen --test linking extended_cli_typespec
python3 scripts/build-api-docs.py --check
```

Cargo uses SDKROOT MacOSX26.2.sdk and the XcodeDefault toolchain first in PATH on
macOS arm64, matching the previous slices.

- [C# API](metadata-api.log): all three structural fixture groups, token lookup,
  tuple names, inline identity, repeated-operand deduplication, immutable snapshots
  and malformed TypeSpec blobs pass under normal warnings-as-errors settings.
- [Runtime](runtime.log): **10 tests pass**, including three TypeSpec tests and
  seven CIL tests. Tuple and both scalar-union alternatives cross the library call;
  intersection reference identity remains intact. A native-format observer executes
  the decoded ldtoken and compares its returned handle with describe_type for the
  inline expression. Returning a handle from the CLI method signature itself is
  not admitted by this bounded writer. Invalid row/blob/nil/out-of-range/wrong-table
  operands fail before execution.
- [Regression](regressions.log): **12 previous extended tests pass** (six tuple,
  three union, three intersection).
- [Native](native.log): one test executes four cases on arm64: tuple result 84,
  Int32 and Boolean alternatives result 42, interface intersection result 42.
- [API snapshot](api-snapshot.log): passes. Host-only TypeSpecification and module
  collection/lookup are documented manually with XML summaries; the guest reference
  assembly is unchanged. Website content reviewed, without unrelated website build.

## Raven main: observed coverage and remaining gap

At the author's direction, tests use unified Raven **main**, revision
`9b8d8f5a171473e22d93f73fbb7a2b5fa2d21a3d`. No Raven source or porting-branch change.
[Artifact hashes and native commands](raven-validation.json) record actual inputs.

```sh
# From /Users/robert/Projects/Raven:
dotnet build src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 \
  -p:UseRavenCoreReference=false -p:WarningLevel=0 \
  -p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj \
  -o /Users/robert/Projects/neoclr/target/cli-typespec-20261114/compiler
# From neoCLR, using that compiler with the existing source-core library cohort:
NeoClrBundleRoot=$PWD/target/cli-typespec-20261114/bundle \
  dotnet target/cli-typespec-20261114/compiler/rvnc.dll neoclr \
  --project samples/structural-values/StructuralValues.rvnproj
python3 scripts/build-native-project.py --project samples/structural-values/StructuralValues.rvnproj \
  --bundle target/cli-typespec-20261114/bundle --aot target/debug/neoclr-codegen \
  --profile http --output target/cli-typespec-20261114/raven-native-checked
target/cli-typespec-20261114/raven-native-checked/app
```

The staging bundle retains the previously qualified source-core library files and
catalog, with the freshly built main compiler in sdk/tools/rvnc. Staging lib uses
real directory entries so bundle containment checks remain enforced; the initial
symlinked lib failed that check and was replaced without changing library contents.
Interpreter execution uses the freshly built target/debug/neoclr, the manifest's
runtimeSeed, all modules and objectRoot, with --execution interpreter and the
compiled StructuralValuesDemo.dll. No implicit packaged runtime substitution.

[Main build](raven-build.log) and [source compilation](raven-sample-build.log) pass.
Both [interpreter](raven-interpreter.log) and [native](raven-native.log) print
`Structural Value round-trips passed`. That sample checks represented TypeInfo,
nominal/structural distinction, union alternatives/defaults, tuple values,
intersection TypeInfo and reference identity, null and nested Value transport.
This is Raven's current native persistence path, not extended-CLI output.

The [source probe](../../../tests/fixtures/cli-typespec/RavenConsumer.rvn) resolves
Example.Values.Echo from the new extended tuple library, but [emission fails](raven-extended-import.log)
with **NEOMETA003: extended CLI dependencies require WriteExtendedCliAssembly output**.
The reader/import contract reaches the existing legacy-output guard; Raven still
selects WriteNativeAssembly. Consequently the complete Raven → extended dependency →
execution path is **not qualified**. Migrating writer selection/admission (including
parameter/declaration metadata and scoped imports) is subsequent integration work.
No Runtime Contract option or compiler behavior was silently changed, and no merge
into the Raven porting branch was attempted.
