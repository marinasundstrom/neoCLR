# Compact native-integer and U4 arrays — 2026-11-27

The extended reader accepts ldelem.i/stelem.i for IntPtr/UIntPtr storage. The existing
native stack category and unsigned-storage adaptation preserve all admitted bits.
ldelem.u4 maps to the existing I4 load category: signedness is selected by later
operations such as conv.u8, not encoded as a separate evaluation-stack type.

Primary references: [ldelem.i](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem_i?view=net-10.0)
and [stelem.i](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.stelem_i?view=net-10.0).
Executable .NET controls establish unsigned-I4 load/widening behavior as well.

## Validation

- C# produces IntPtr/UIntPtr fixtures with signed extremes, -1, zero and4294967338;
  UInt32 includes values crossing the high bit and4294967295, followed by conv.u8.
  Each .NET control returns42. Exact body snapshot round-trip passes.
- Both engines pass all three fixtures and the preceding I4, narrow and floating/I8
  controls. Null and empty-array reads retain NullReference/IndexOutOfRange faults.
- Decoder tests verify the three one-byte opcodes and preserve existing framing tests.
- Raven compiles a nint[] program with a value above 32 bits. A controlled test copy
  replaces five typed operations with native compact forms; both engines return42.
  The source converts its selected value to long for arithmetic, preserving existing
  Raven numeric operator availability rather than modifying the compiler.
- API fingerprints pass. Manual scope and website status updated; no website build.

The checks ran on a 64-bit host with native execution on macOS ARM64. Generated
native-integer expected constants reflect that host width; this is not a 32-bit
qualification. No raw pointer arrays are admitted by the new storage check.

## Reproduction

Metadata commands: --extended-native-compact-arrays OUTPUT and
--compact-native-array-raven INPUT.dll OUTPUT.dll. The normalizer is solely for this
known native-integer-only probe, not an assembly optimizer. Rust: cargo test --test
cli_nominal_extended compact_; cargo test -p neoclr-codegen --test linking compact_;
cargo test --lib cil::array_token_tests. Use CARGO_INCREMENTAL=0 and the Xcode SDK.

Compile saved Consumer.rvnproj with rvnc.dll neoclr --project, then normalize the
RavenNativeCompactArrays.dll output. Execute RavenNormalized.dll with full extended
core as --module/--object-root and target/cli-full-core-qualification-20261126/Seed.neoil
as --system. Interpreter: --execution interpreter --show-result. Native: --execution
jit --jit-compiler target/debug/neoclr-codegen --jit-host
target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

Writer output and Runtime Contracts are unchanged. Raw pointer arrays, Boolean/Char
aliases, compact reference operations, native-sized indices, compiler implementation
library/emitter gaps, default-format cleanup and final handoff remain open.
