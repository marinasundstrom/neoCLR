# CLI Boolean evaluation alignment — 2026-11-14

Boolean remains a distinct signature/storage/boxing/introspection type. Evaluation
uses Int32: unsigned byte loads zero-extend, stores truncate, comparisons yield
0/1, and branches test zero/nonzero. This replaces the previous typed Boolean
stack workaround and removes the scalar comparison branch adapter.
[Research, compatibility and limits](../../design/extended-cli-v1.md#boolean-evaluation-stack-alignment--2026-11-14).

The Rust verifier, interpreter, C# graph verifier and native scalar/value/inlining
paths agree. Existing ldc.bool remains an I4 0/1 shorthand; extended CLI emits
ldc.i4.0/1. No metadata feature bit or signature grammar changes. Raw IL Boolean
arithmetic is now integer evaluation; Raven source typing and operators are unchanged.
Rust host Value gains BooleanBits(u8), requiring exhaustive-match updates.

## Evidence

- [Raven interpreter](raven-final.log) and [native arm64](raven-native-final.log):
  23 cases from Booleans.rvn in each of native NEOX and extended CLI (46 per engine).
  Covers literals, !, <=/>=/!=, locals, eager AND, false OR and calls.
- [Boolean interpreter contracts](boolean-final.log) and
  [native storage contracts](native-storage-final.log): 14 shared scenarios cover
  I4 comparison arithmetic, bitwise operations, byte truncation/zero extension,
  locals, arguments/returns with and without inlining, records, managed references,
  erased values, zero/nonzero branches and Boolean/I4 control-flow joins.
  Additional interpreter checks cover host return identity, arrays, pointers,
  boxes and noncanonical conditional-output results.
- [Conditional union outputs](conditional.log): all four existing cases pass;
  conditional-result tracking retains I4 storage compatibility.
- [Library regression](library.log): 436 passed, five explicitly ignored.
- [CLI reader and arithmetic/bitwise/comparison regression](runtime.log): 37 tests
  pass, including ordinary CLI comparison results consumed as integers.
- [Shift/division, bit and typed verifier regression](stack-regression.log): 18 pass.
  [Native incompatible-category rejection](native-invalid.log) also passes.
- [Storage/object regression](storage-regression.log): union cases, all ten object
  display and all 37 equality/boxing tests pass. Its old pointer-negative test
  expected Boolean-to-I4 storage rejection; that expectation was corrected to
  Int64-to-I4 rejection. [Final pointer/storage/conversion checks](storage-final.log)
  pass all 33 tests, verifying the correction and existing value storage.
- [C# metadata contract checks](metadata.log): graph flow/locals, arithmetic,
  bitwise, conversion, signatures and reservation checks pass. This includes
  execution on .NET, 108 checked-arithmetic cases and 852 checked-conversion cases.
- [Shared JIT/AOT inlining checks](inlining.log): three pass, one opt-in qualification
  ignored. [Raven probe](probe.log) preserves atomic NEOMETA003 for unsupported
  branches and successful native branch emission.
- [API snapshot](api.log) passed; [targeted Raven formatting](format.log) completed
  with an existing workspace-load warning. No unrelated website build.

## Reproduction

Use DOTNET_ROOT=/Users/robert/.dotnet and prepend it to PATH. Build
Raven/src/Raven.Compiler/Raven.Compiler.csproj with -f net10.0 -m:1
--disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0,
-p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj,
and -o target/cli-boolean-stack-20261114/compiler ([build](build.log)).
Generate into a fresh directory with the same filename/assembly identity:

```
dotnet target/cli-boolean-stack-20261114/compiler/rvnc.dll neoclr \
  --extended-cli --library -o OUTPUT/Booleans.dll \
  samples/metadata-forwarding/Booleans.rvn
```

The native fixture uses the prior comparison-slice compiler with --library and
without --extended-cli. Neither primitive-only fixture needs an explicit core
reference. Both are kept unmodified during execution; NEOX imports use their exact
generated module/function identities rather than rewriting artifacts.

```
cargo test --test boolean_stack --test cli_booleans --test union_out
cargo test --test cil --test cli_metadata --test cli_extended_arithmetic \
  --test cli_extended_bitwise --test cli_extended_comparisons
cargo test --test bits --test typed_verifier --test cli_extended_division \
  --test cli_extended_shifts
cargo test --test pointers --test value_storage --test checked_conversions
cargo test -p neoclr-codegen --test linking boolean
cargo test -p neoclr-codegen --lib inlining::tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests \
  -p:WarningLevel=0 -- --boolean-stack
python3 scripts/build-api-docs.py --check
```

Native linking uses XcodeDefault's toolchain on PATH and MacOSX26.2.sdk via SDKROOT.
Build NeoClrMetadataProbe.csproj with the same metadata override. Run --extended-cli
with core target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll,
tests/fixtures/cli-authoritative/tuple-library.dll,
samples/metadata-forwarding/Forward.rvn and a fresh output directory.
[Provenance and hashes](provenance.json) identifies both repositories and artifacts.

This qualifies the bounded primitive Raven sample and selected runtime storage
contracts. Extended input branches, wider/unordered/reference comparisons and
broader application output remain gaps. Runtime Contract settings, .NET target
behavior, native output defaults and type hierarchy semantics are unchanged.
