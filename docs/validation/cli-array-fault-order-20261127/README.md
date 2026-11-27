# Array fault ordering — 2026-11-27

The interpreter previously converted the index to usize before checking the array
receiver. A negative value therefore reported IndexOutOfRange even when the array
was null. Native code already checked null first. Move interpreter index validation
after its null-receiver check; operand expression evaluation order is unchanged.

This changes the observable interpreter fault for combined null/negative operands
to NullReference, matching .NET controls and existing native behavior. Non-null
arrays retain their negative/high-index bounds faults. Terminal faults remain
terminal; no guest exception handling or new metadata encoding is introduced.

## Validation

- ExtendedNativeIndexChecks adds NegativeNull, HighNull and NegativeI4Null cases
  for reads/writes and scalar element addresses. All four typed/compact Int32/String
  fixtures pass .NET controls and exact snapshot round-trips on the 64-bit host.
- Before the fix, the interpreter contract test fails with IndexOutOfRange where
  NullReference is required; before.log preserves that failure.
- After the fix, both engines pass all cases, including preceding non-null
  negative/high-index bounds controls and valid accesses. Native validation is
  macOS ARM64. Fixtures are the updated tests/fixtures/cli-native-indices images.
- Eight interpreter compact-array regressions pass. API reference fingerprints pass.
- Raven compiles the negative-index null-array probe with its expected suppression
  warning. Original typed and normalized compact output both produce NullReference
  at Main instruction 14 in both engines. Four JSON reports capture exits/diagnostics.
  This is source-behavior preservation; authored controls isolate instruction fault order.

## Reproduction

Generate fixtures using metadata tests `--extended-native-indices OUTPUT`.
Run `cargo test --test cli_nominal_extended native_array_indices` and
`cargo test -p neoclr-codegen --test linking native_array_indices`, then interpreter
`compact_` regression tests. Use CARGO_INCREMENTAL=0 and Xcode SDK.

Compile Consumer.rvnproj with rvnc.dll neoclr --project. A controlled copy replaces
one typed array load using `--compact-reference-array-raven INPUT.dll OUTPUT.dll`;
that helper is restricted to this known homogeneous sample.

Run each Raven image with full core at
`target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll` as module
and object-root, and `target/cli-full-core-qualification-20261126/Seed.neoil` as system.
Use interpreter --show-result, or jit with target/debug/neoclr-codegen and
`target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Expected exit is 1 with NullReference.

No compiler source, Runtime Contract or format-default changes. Broader array
covariance/store checks, native allocation lengths, compiler gaps, full-library
qualification and final integration handoff remain open.
