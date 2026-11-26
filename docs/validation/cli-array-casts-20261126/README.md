# Array reference tests and casts — 2026-11-26

The extended CLI writer now persists array operands for `isinst` and `castclass`
using standard SZARRAY TypeSpecs. The runtime reader admits those operands and
lowers them to the existing reference operations. No new opcode, feature bit,
array layout or language behavior is introduced. Type-token rejection diagnostics
now identify the unsupported signature.

The comparison is CLI array identity, exact-element casts, null tests and failed
casts. Existing [mutable-array invariance](../../array-variance.md) remains a deliberate
neoCLR divergence from CLR reference-array covariance. Terminal InvalidCast remains
exception-free; no catchable exceptions are introduced.

Validation commands (matching metadata DLL copied beside Raven's driver):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-array-casts tests/fixtures/cli-array-casts
dotnet path/to/rvnc.dll neoclr --extended-cli --library --bootstrap-intrinsics --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll --object-library RavenObjectRoot2 -o tests/fixtures/cli-array-casts/RavenArrayCasts.dll samples/metadata-forwarding/array-casts/Consumer.rvn
cargo test --test cli_nominal_extended cli_array_casts
cargo test -p neoclr-codegen --test linking cli_array_casts
python3 scripts/build-api-docs.py --check
```

The authored fixture checks exact metadata snapshots and executes both standard
and extended images on the CLR. It compares array identity after tests and casts,
checks null and mismatched element types, and covers scalar, Object and jagged
array elements. Raven exercises array patterns, extraction, null and mismatch.
The focused core fixture supplies an explicitly registered generic array backing,
as native array type tests require the platform core's backing contract. It does
not add that test type to the persisted application.

The bootstrap reference and Object-root override are test harness dependencies,
not new compiler settings or a qualification of full class-library execution.
Raven compiler source and emission semantics remain unchanged.

Full-core retry with the matching metadata library passes the Object[] reference
test and reaches `extended CLI instruction outside profile: tuple.new`. The source
project is `target/cli-method-bounds-20261121/full-core/full-core.rvnproj`.
Full emission/execution and the default-format switch remain open.

Validation also exposed two adjacent runtime gaps: native allocation lowering now
retains array backing specializations even when no array local or return declares
the shape, and retains jagged-array backing projections. Invalid dynamic array casts
now consistently report InvalidCast in the interpreter, instead of RuntimeError.
These changes preserve allocation layout and mutable invariance.

Results: the dedicated C# authoring/CLR check passes; interpreter and native tests
pass all fourteen authored/Raven success entries and three InvalidCast entries.
The API source/reference fingerprint check passes. Website metadata overview and
host API documentation are updated; no unrelated website build was run.

Focused regressions pass: `cargo test --test reference_arrays` (15 tests, including
mutable invariance and existing array type tests) and
`cargo test -p neoclr-codegen --test console native_scalar_arrays_preserve_types_defaults_roots_and_faults`
(one native test). These cover the changed cast fault category and backing retention
without expanding validation to unrelated platform capabilities.
