# Native unit boxing — 2026-11-27

The existing inhabited unit value (runtime Type::Void) now uses the native scalar
box projection, including exact-tag isinst and unbox.any queries. Private box tags,
payload allocation, null checks and mismatch failures are reused. This does not add
a new ABI, CLI instruction or metadata feature. No-result functions still have no
value to box; unit remains distinct from null and no-result.

## Validation

- C# --extended-unit-boxes authors a nominal fieldless System.Void type with the
  existing 0x82 unit binding. Snapshot round-trip is exact. The stock CLR control
  executes it as an ordinary test-assembly fieldless value type, not CLR core Void.
  Box/isinst/unbox returns 42; two boxes have different references; wrong-type and
  null unboxing throw InvalidCastException and NullReferenceException respectively.
- Interpreter unit_boxes test verifies result 42 for round-trip and distinct-reference
  controls, InvalidCast for a boxed Int32 and NullReference for null.
- Native unit_boxes test exercises all four paths with the same expected outcomes.
- Raven main builds the saved project against full System.Runtime. Its unconstrained
  generic Roundtrip<unit> and direct unit/object casts return 42 in both engines.
- Full SignalsDemo passed the interpreter in the preceding internal-owner checkpoint.
  Native compilation now passes unit-box admission but reaches a later error:
  `metadata origin does not match its definition or assembly`. This remains to be
  isolated; full Signals native execution is not yet qualified.

Run rvnc.dll neoclr --project with the saved project. Run RavenUnitBoxes.dll with
full System.Runtime from sha256.txt as --module and --object-root, and
 target/cli-full-core-qualification-20261126/Seed.neoil as --system. Interpreter uses
--execution interpreter --show-result. Native uses --execution jit --jit-compiler
 target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
CARGO_INCREMENTAL=0 and the repository Xcode SDK were used for Rust builds.

This closes the native unit-boxing gap encountered by the migration; reflection
origin projection, other complete-library gates and default-format/handoff work
remain open. No compiler source or Runtime Contract changes.
