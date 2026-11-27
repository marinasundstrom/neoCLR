# Compact I4 array instructions — 2026-11-27

Raven's ordinary .NET emitter selects compact array opcodes in
ExpressionGenerator.EmitStoreElementByRuntimeType and its corresponding load path.
The extended reader previously accepted only typed, token-bearing element operations.
It now accepts ldelem.i4/stelem.i4 and derives storage identity from the array, retaining
Int32, UInt32 and imported Int32 enum storage. Existing runtime instructions implement
bounds/null checks and I4 stack adaptation. No new native instruction or metadata bit.

## .NET comparison

Primary references: [ldelem.i4](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem_i4?view=net-10.0)
and [stelem.i4](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.stelem_i4?view=net-10.0).
The opcodes have no token operand and use the I4 evaluation category. Executable .NET
controls additionally establish the tested enum and unsigned-storage behavior.
The bounded loader still requires I4 indices; native-sized indices and other compact
forms remain separate gaps. Invalid element widths reject during decoding rather
than permitting unchecked reinterpretation. No catchable exceptions are introduced.

## Validation

- The C# probe authors typed fixtures, then substitutes the compact operations. Four
  nops replace each removed token, preserving all method headers and branch targets.
  Parsing uses actual instruction operand lengths, never raw byte-pattern searches.
- Exact compact-body snapshot round-trip and .NET controls pass for the enum consumer.
  Int32/UInt32 controls return42; enum defaults/undefined -1 are preserved. Null and
  empty array reads report expected exception categories. A Byte-array mutation is
  retained as a malformed-width rejection fixture, not executed as valid CLR input.
- Focused interpreter/native tests pass for all valid fixtures, including terminal
  null/bounds fault categories; the interpreter-side loader test rejects WrongWidth.
- Decoder unit tests check the compact forms consume no tokens and retain existing
  token-framing checks. The preceding 218-test nominal suite remains applicable to
  unchanged token-bearing lowering; focused tests exercise the new operation arms.
- Raven Consumer.rvn compiles against the full extended core. A test copy replaces
  its five typed I4 array operations with compact forms; both engines return42.
  This is reader/runtime compatibility evidence, not changed compiler emission.
- API fingerprint checks pass; manual and website scope updated without website build.

## Reproduction and limits

Metadata test commands: --extended-compact-arrays OUTPUT and --compact-array-raven
INPUT.dll OUTPUT.dll. The latter is only for this known I4-only probe, not a general
assembly optimizer. Run cargo test --test cli_nominal_extended compact_i4;
cargo test -p neoclr-codegen --test linking compact_i4; cargo test --lib cil::array_token_tests.
Rust uses CARGO_INCREMENTAL=0 and the Xcode SDK.

Compile saved Consumer.rvnproj with rvnc.dll neoclr --project; normalize the output
using the test command. Run RavenCompactNormalized.dll with the full extended core as
--module/--object-root and target/cli-full-core-qualification-20261126/Seed.neoil as
--system. Interpreter uses --execution interpreter --show-result. Native uses
--execution jit --jit-compiler target/debug/neoclr-codegen --jit-host
target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

Writer output remains token-bearing. Other compact element opcodes, reference array
covariance, compiler implementation-library failures, init-only/array-address emitter
gaps, default-format cleanup and final handoff remain open. Runtime Contracts unchanged.
