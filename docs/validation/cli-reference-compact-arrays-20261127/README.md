# Compact reference arrays — 2026-11-27

Standard 0x9A (ldelem.ref) and 0xA2 (stelem.ref) lower to existing typed runtime
operations. Element identity comes from the array operand; scalar storage is rejected.
Primary references: [ldelem.ref](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem_ref?view=net-10.0)
and [stelem.ref](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.stelem_ref?view=net-10.0).

## Evidence

- C# authors Class, Object, String and Jagged fixtures. Each .NET control returns 42;
  initialized nulls, stored reference identity and subsequent null replacement pass.
  Null and empty-array reads throw the expected .NET exceptions. Exact snapshots pass.
- Interpreter and native controls pass all four fixtures and their null/bounds faults.
  An invalid reference load from Int32 array storage is rejected by the reader.
- All six interpreter compact-array tests pass, including preceding integer/floating
  families. Native reference tests pass on macOS ARM64.
- All six array decoder tests pass; API reference fingerprints are current.
- Raven compiles the saved project. The test normalizer replaces five typed array
  operations with compact reference operations in a copy; both engines return 42.
  The original source and compiler semantics are unchanged. Interpreter output is
  captured; native execution returns process exit 42 with no output.

The Object fixture explicitly casts to the bootstrap Object view. It does not prove
implicit class-to-bootstrap-Object assignment. Covariant array views and dynamically
checked incompatible stores are not covered or implemented by this change; the existing
exact array contract remains. These are alignment gaps, not deliberate divergences.
No writer-default, public API, Runtime Contract or compiler-source change.

## Reproduce

C# test commands: `--extended-reference-compact-arrays OUTPUT` and
`--compact-reference-array-raven INPUT.dll OUTPUT.dll`. Only normalize this known
homogeneous sample: the helper replaces all typed element operations without type
analysis. Rust: `cargo test --test cli_nominal_extended compact_`,
`cargo test -p neoclr-codegen --test linking compact_reference`, and
`cargo test --lib cil::array_token_tests`, using CARGO_INCREMENTAL=0 and Xcode SDK.

Compile Consumer.rvnproj with rvnc.dll neoclr --project, then normalize its output.
Execute RavenNormalized.dll with full core at
`target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll` as module
and object-root, and `target/cli-full-core-qualification-20261126/Seed.neoil` as system.
Use interpreter --show-result, or jit with target/debug/neoclr-codegen and
`target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.

Full implementation-library compilation, remaining migration gaps, default-format
cleanup and final integration handoff remain open.
