# Compact narrow integer arrays — 2026-11-27

Standard ldelem.i1/u1/i2/u2 and stelem.i1/i2 now decode and lower through existing
array storage operations. The array retains Byte/SByte/Int16/UInt16 identity. A compact
load explicitly applies its signed/unsigned extension after reading, independently
of the array's declared signedness. Stores retain existing storage truncation. Null
receivers adapt to the opcode's storage category; no allocation or new runtime opcode.

## .NET comparison and checks

Primary sources: [ldelem.i1](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem_i1?view=net-10.0),
[ldelem.u1](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem_u1?view=net-10.0),
and [stelem.i1](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.stelem_i1?view=net-10.0).
Executable controls establish the paired 16-bit operations and cross-signedness cases.

- Eight C# fixtures combine four storage types and signed/unsigned compact loads.
  Each writes and reads 13 values spanning signed limits, truncation boundaries,
  negative values, zero and Int32 extremes. All .NET Main controls return42.
- Exact snapshot round-trip passes. The test helper parses instructions and replaces
  typed operations with compact forms plus four nops, preserving branch/body offsets.
- Both engines pass all eight fixtures plus the earlier I4/I8/floating regression
  fixtures. Null and empty-array reads retain matching terminal fault categories;
  no catchable exceptions are introduced.
- Decoder tests cover six new operand-free opcodes and previous framing checks.
- Raven Consumer.rvn uses explicit byte casts and a byte[]; it compiles against the
  full extended core. A controlled copy normalizes five typed operations to u1/i1.
  Both engines return42. Compiler emission and writer defaults are unchanged.
- API fingerprints pass; manual scope and website status updated without website build.

## Reproduction and remaining gaps

Metadata commands: --extended-narrow-compact-arrays OUTPUT and
--compact-byte-array-raven INPUT.dll OUTPUT.dll. The normalization helper is for this
known byte-only probe, not a general optimizer. Rust checks: cargo test --test
cli_nominal_extended compact_; cargo test -p neoclr-codegen --test linking compact_;
cargo test --lib cil::array_token_tests. Use CARGO_INCREMENTAL=0 and the Xcode SDK.

Compile the saved Consumer.rvnproj with rvnc.dll neoclr --project. Normalize its
RavenNarrowCompactArrays.dll, then execute RavenNormalized.dll with full extended core
as --module/--object-root and target/cli-full-core-qualification-20261126/Seed.neoil
as --system. Interpreter: --execution interpreter --show-result. Native: --execution
jit --jit-compiler target/debug/neoclr-codegen --jit-host
target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

Boolean and Char aliases are not admitted by these new width checks; their existing
typed-array behavior is unchanged. Qualification of those representations remains
open, as do native-int/reference compact forms, native-sized indices, compiler
implementation-library/emitter gaps, default-format cleanup and handoff. Runtime
Contract settings and persisted metadata structure are unchanged.
