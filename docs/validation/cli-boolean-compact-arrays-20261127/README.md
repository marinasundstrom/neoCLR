# Compact Boolean arrays — 2026-11-27

The reader's byte-storage admission now includes Boolean. Existing runtime storage
already retains noncanonical bytes and truncates I4 stores; loads reuse the selected
signed/unsigned extension. The nominal Boolean array identity is retained.

[ECMA-335](https://ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf)
I.8.7 and III.1.1.1 distinguish storage and verification/stack types, including Boolean
byte storage. Executable .NET controls below check the actual compact instructions.
This is an admission correction, not a new Boolean or failure semantic.

## Validation

- Two authored fixtures use ldelem.i1 and ldelem.u1 respectively, with stelem.i1.
  Each tests 16 values: Int32 extrema, -65537, -1, zero, 127, 128, 255, 256,
  32767, 32768, 65535, 65536, 2, 257 and 511. The expected result truncates to a
  byte and applies the selected signed/unsigned extension.
- Both .NET controls return 42 and snapshot exactly. Null and empty-array reads
  produce NullReferenceException and IndexOutOfRangeException.
- Both neoCLR engines return 42 and preserve corresponding terminal faults.
  Seven interpreter compact-array tests pass, including previous scalar/reference
  cases and scalar rejection. Native qualification ran on macOS ARM64.
- Raven compiles the bool-array source against full extended System.Runtime. A
  test-only copy replaces six typed operations with 0x91/0x9C and keeps offsets
  using NOPs. Both engines exit 42. This is normalized evidence, not a change to
  the writer's default instruction choices.
- API reference fingerprints pass. No new public API or website build.

## Reproduce

Metadata tests: `--extended-boolean-compact-arrays OUTPUT`. Normalization:
`--compact-byte-array-raven INPUT.dll OUTPUT.dll`. Use only this homogeneous sample;
the normalizer replaces every typed element instruction without analyzing its type.
Rust: `cargo test --test cli_nominal_extended compact_` and
`cargo test -p neoclr-codegen --test linking compact_boolean`, with CARGO_INCREMENTAL=0
and the Xcode SDK. Compile the saved project with rvnc.dll neoclr --project.

Run normalized output with full core at
`target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll` as module
and object-root, and `target/cli-full-core-qualification-20261126/Seed.neoil` as system.
Use interpreter --show-result, or jit with target/debug/neoclr-codegen and
`target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.

Compiler source, Runtime Contracts, writer defaults and Raven semantics are unchanged.
Character aliases, native-sized array indices, covariance/incompatible stores,
full-library compilation and default-format/handoff gates remain open.
