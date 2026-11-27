# Native-sized allocation lengths — 2026-11-27

The metadata API now authors newarr with I4 or native counts, including raw ldlen
results. The extended reader retains native stack width. Interpreter support already
existed; native profile and lowering now check full-width counts before calling the
existing Int32-count ABI. No new instruction or helper ABI is needed.

Negative native counts retain RuntimeError; values above the existing Int32 array
limit retain ArrayLimitExceeded. .NET controls report OverflowException for both
invalid values tested. We preserve the existing neoCLR terminal failure categories,
not CLR exception classes. Array size/resource limits and initialization are unchanged.

## Evidence

- Four authored images cover Byte, Int32, String and jagged arrays. Counts zero/one,
  direct ldlen-to-newarr, -1 and 4294967296 pass .NET controls and exact round-trips.
- Both engines pass valid length results and require the stated terminal failures.
  The high count has a zero low word: truncating before validation would incorrectly
  allocate an empty array and fail the regression assertion. Qualification is 64-bit,
  with native execution on macOS ARM64.
- Eight interpreter and seven native compact-array regressions pass. API reference
  fingerprints pass. No website build.
- Raven Provider.rvn returns nint 1. A metadata-authored caller uses it directly as
  newarr count and returns 42 in both engines. This tests the boundary; the public
  Array<T>.Create API still takes Int32 and receives no new overload in this slice.
- The Raven driver hash is unchanged from the prior implementation-library audit
  (5dbc9323bdc41e3ac493a12938f6207cb3c4cebba088c710c835d51120c61098).
  Compiler member/call guards remain, so unchanged failing library builds were not
  repeated. This does not close the full-library prerequisite.

## Reproduction

Metadata commands: --extended-native-lengths OUTPUT and --native-length-raven
PROVIDER.dll OUTPUT.dll. Rust: cargo test --test cli_nominal_extended native_array_lengths;
cargo test -p neoclr-codegen --test linking native_array_lengths; compact_ filters
for both regression suites. Use CARGO_INCREMENTAL=0 and Xcode SDK.

Compile the saved provider project with rvnc.dll neoclr --project; author the harness.
Run with provider and full core at
`target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll` as modules,
the latter as object-root, and `target/cli-full-core-qualification-20261126/Seed.neoil`
as system. Use interpreter --show-result, or jit with target/debug/neoclr-codegen
and `target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.

Checked reservation authoring remains unchanged. Compiler source, Runtime Contracts,
public Array.Create signature and output defaults are unchanged. Covariance/store
checks, full-library compilation, default-format cleanup and handoff remain open.
