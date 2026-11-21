# Floating arithmetic in extended CLI bodies — 2026-11-21

The nominal-body loader now admits CLI F operands for add/sub/mul/div/rem/neg.
Single loads already widen to the existing Double evaluation representation; storage
and return boundaries retain Single rounding. Integer behavior is unchanged. Bitwise
and shift operands remain integer-only; mixed I4/F arithmetic rejects before execution.
No opcode, metadata extension, Raven language rule or Runtime Contract setting changes.

This follows ECMA-335 I.12.1.3 and III binary numeric operations, including III.3.55
[rem](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
CLI rem uses truncating remainder. It is not Math.IEEERemainder. The existing interpreter
already implements these operations. Native admission exposed a missing floating rem;
the value backend now lowers it to platform fmod/fmodf. This avoids incorrect division/
truncation/multiplication approximations for huge quotients and subnormals. Those symbols
are native link dependencies (provided by macOS libSystem; other linkers may require
libm). This slice qualifies macOS ARM64, not a new cross-platform support claim.

All 62 extended nominal tests pass. Both native tests pass (Raven plus authored CLI/NEOX
boundaries). The C# authoring/.NET comparison and API fingerprint check pass.
Saved logs and fixture hashes accompany this report.

## Evidence and reproduction

Use the repository DOTNET_ROOT/PATH and macOS SDKROOT environments:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-arithmetic fresh/contracts
dotnet target/cli-literal-fields-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-literal-fields/NativeLiteralFields.dll -o fresh/RavenArithmetic.dll samples/metadata-forwarding/floating-arithmetic/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking floating_arithmetic
python3 scripts/build-api-docs.py --check
```

Create the fresh output directory before compilation. Raven compiler source revision
5cadb9164 is the matching compiler recorded in the preceding literal-field slice.
No compiler source changes or new target-specific emission cases are needed.

- The Raven sample covers all six arithmetic operations, Single argument/return storage,
  negative-zero division, infinities, negative remainder, and NaN-producing remainder.
- C# authoring compares the arithmetic results with ordinary .NET execution and emits
  extended CLI fixtures. The Rust loader rejects float shifts/complement and mixed
  integer/floating addition. Accepted mixed Single/Double arguments share CLI F.
- Boundary checks cover Single rounding, signed zero, subnormal remainder and a quotient
  too large for the naive division/truncation implementation. Native tests exercise the
  extended CLI contracts plus a separate legacy NEOX direct Single rem fixture.
  Legacy native mixed Single/Double authoring still lacks the CLI loader’s F widening;
  that pre-existing bridge gap is not claimed fixed here.
- No public API signatures change. The API maintenance snapshot is checked; no unrelated
  website build or full-core rebuild is required.

The prior full-core result remains the current gate: all 263 original sources reach
ReadOnlySlice<T> declaration rejection. Generic/memory-view declarations and other
migration gaps still prevent full-core/default-format qualification. This body fix does
not claim those gates are complete.
