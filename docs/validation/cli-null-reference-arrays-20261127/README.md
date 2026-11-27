# Literal-null compact reference arrays — 2026-11-27

The isolated audit identified a loader dependency on Object scope for
ldnull/ldelem.ref. This slice removes that dependency using existing internal null
transport rather than synthesizing an assembly-qualified Object type.

For a receiver proven to be literal null, compact load lowering selects existing
null storage as its internal element reference type. The runtime array operation
still executes and faults. Its unreachable result retains the literal-null analysis
marker, so downstream reference consumers use existing null adaptation. Compact
stores with a literal-null value use the same storage; stores with known reference
values retain their category. Non-null arrays retain their element contracts.
No new opcode, public API, metadata encoding or assembly dependency is introduced.

## Evidence

- Metadata tests assert the five scope-audit images contain no Object TypeRef and
  round-trip exactly. Three null-array cases execute on .NET with NullReferenceException:
  discarded compact load, compact null store, and compact load returned as String.
- Both-engine tests admit and verify all three images and require the corresponding
  terminal NullReference fault. They do not merely check a failing exit status.
  The String-return case exercises downstream reference adaptation.
- Eight interpreter compact-array tests pass; focused native null-array tests pass
  on macOS ARM64. Existing literal-identity semantics are unchanged.
- Raven Consumer.rvn compiles with its expected null-suppression warning. Original
  typed output and a copy with its single load changed to ldelem.ref both reach
  NullReference at Main instruction 14 in both engines. See four JSON reports.
  This Raven sample uses a typed local; authored fixtures separately prove the
  literal-null/no-Object-scope path. No compiler-source/default changes are implied.
- API reference fingerprints pass. No website build.

## Reproduction

Generate controls with metadata tests `--string-scope-audit OUTPUT`. Rust:
`cargo test --test cli_nominal_extended compact_` and
`cargo test -p neoclr-codegen --test linking compact_literal_null`, using
CARGO_INCREMENTAL=0 and Xcode SDK. Compile Consumer.rvnproj with rvnc.dll neoclr
--project, then create the compact copy with `--compact-reference-array-raven`.
The normalizer is only for this known String-array-only sample.

Run each Raven image with full core at
`target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll` as module
and object-root, and `target/cli-full-core-qualification-20261126/Seed.neoil` as system.
Use interpreter --show-result, or jit with target/debug/neoclr-codegen and
`target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Expected exit is 1 with NullReference, not 42.

The implementation preserves terminal-failure semantics; it does not add catchable
exceptions or automatic literal interning. Array covariance/store checks, compiler
gaps, full-library/default-format qualification and handoff remain open.
