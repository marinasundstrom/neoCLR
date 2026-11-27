# Compact I8/R4/R8 arrays — 2026-11-27

The reader now decodes six further standard compact element instructions, without
tokens: I8 load/store, R4 load/store and R8 load/store. Shared lowering derives the
array's exact storage, accepts Int64/UInt64 for I8, and keeps Single/Double storage
distinct. It reuses the established I8 and floating evaluation-stack contracts and
Single storage rounding/load promotion. Literal null uses the expected storage type.
No new runtime operation, metadata feature or compiler contract.

## Comparison and validation

Primary references: [ldelem.i8](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem_i8?view=net-10.0),
[stelem.i8](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.stelem_i8?view=net-10.0),
and [ldelem.r4](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem_r4?view=net-10.0).
The executable .NET control also checks the opcode values and behavior for each pair.

- C# produces four fixtures (Int64, UInt64, Single, Double), replacing typed operations
  with the corresponding compact opcodes. Nops preserve offsets; instruction framing
  is parsed rather than searched by byte value. Exact snapshot round-trip passes.
- Integer tests write/read MinValue, MaxValue, -1 bits, zero and42. Float tests cover
  1.25, 16777216, both infinities and NaN. All four CLR Main controls return42.
- Null and empty-array read controls throw the expected .NET exceptions. Both neoCLR
  engines retain corresponding terminal fault categories, without catchable exceptions.
- Focused interpreter/native tests pass for all four fixtures and the preceding I4
  fixtures. Decoder tests check all six opcodes have no operands and retain framing.
- A Raven Double-array program compiles against the full extended core. A controlled
  test copy replaces five typed array operations with R8 forms; both engines return42.
  This is reader compatibility evidence, not changed compiler or writer emission.
- API source/reference fingerprints pass. Documentation updated without website build.

## Reproduction

Metadata test commands: --extended-wide-compact-arrays OUTPUT; --compact-double-array-raven
INPUT.dll OUTPUT.dll. The latter is solely for the known Double-only sample, not a
safe general assembly optimizer. Compile saved Consumer.rvnproj with rvnc.dll neoclr
--project, then normalize the resulting RavenWideCompactArrays.dll.

Rust: cargo test --test cli_nominal_extended compact_; cargo test -p neoclr-codegen
--test linking compact_; cargo test --lib cil::array_token_tests. Builds use
CARGO_INCREMENTAL=0 and the repository Xcode SDK.

Execute RavenNormalized.dll with the full extended core as --module/--object-root,
using target/cli-full-core-qualification-20261126/Seed.neoil as --system. Interpreter:
--execution interpreter --show-result. Native: --execution jit --jit-compiler
target/debug/neoclr-codegen --jit-host
target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

Writer output and Runtime Contracts remain unchanged. Narrow/native-int/reference
compact forms, native-sized indices, compiler implementation-library failures,
init-only/array-address emitter gaps, default-format cleanup and final handoff remain
open. These tests do not newly qualify arbitrary NaN payload preservation or every
floating rounding mode; existing floating semantics are reused, not redesigned.
