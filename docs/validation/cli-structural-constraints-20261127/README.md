# Structural method constraints — 2026-11-27

## Structural method bounds (2026-11-27)

Closed local nongeneric reference union/intersection method bounds now persist as
GenericParamConstraint -> TypeSpec, with existing 0x51/0x52 signatures and #Nex feature
bits. This keeps the ECMA-335 table/owner structure and neoCLR's structural constraint
identity: conjunctions are not flattened into unrelated nominal rows. .NET does not
interpret these extension signatures; the benefit is preserving existing neoCLR bounds,
with the cost of requiring an extended reader. Ordinary nominal constraints retain CLI
semantics. No new opcode or runtime value representation is introduced.

The writer and C# reader now admit these closed local reference composition operands;
the Rust reader resolves constraint TypeSpecs after signature decoding. Both reject
nil/invalid targets and special-category combinations. All intersection constituents
must be satisfied; any union alternative suffices. The native specialization gate now
uses the existing runtime constraint validator for closed structural bounds, closing a
JIT admission gap found by the direct Raven probe. Symbolic arguments still reject.

Raven's existing emitter needs no source change: its source conjunction and union
bounds already call AddExperimentalStructuralConstraint. Matching metadata DLL/PDB
must be deployed beside rvnc. Runtime Contract ownership/configuration, nullable
annotations and output defaults are unchanged. This is a bounded persistence profile:
imported/constructed/mixed nested structural constraints, full implementation-library
compilation, default-format cleanup and integration handoff remain open. Temporary
carrier bridges elsewhere are unchanged; this mapping is native extended persistence.

## Validation

API-authored union and intersection images retain TypeSpec constraint targets and
exact snapshot bytes. The union accepts Root alone; the intersection requires both
Root and First. An unrelated union argument and an intersection argument missing First
reject. Malformed nil targets and special-category combinations reject in both readers.
The native specialization unit test checks accepted/rejected/unknown arguments.
Direct Raven Union.rvn and Intersection.rvn compile against full extended core and must
return 42 in interpreter and JIT. The latter is the previously failing conjunction
probe, whose unchanged .NET behavior was qualified in the preceding slice.

Reproduction (build runtime/codegen and sync matching metadata DLL/PDB to rvnc first):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-structural-constraints tests/fixtures/cli-structural-constraints
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended constraint
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --lib structural_method_bounds
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking structural_method_constraints
python3 docs/validation/cli-structural-constraints-20261127/run.py
python3 scripts/build-api-docs.py --check
```

The runner records exact commands, exit codes and artifact hashes. No performance,
full-library or arbitrary structural-shape qualification is implied.

Recorded checks: 14 runtime constraint tests, one native specialization unit test and
one native linking test (covering both union/intersection images) passed. Existing
scalar-union authoring passed. The older intersection check initially failed because
it expected already-supported static interface helpers to reject; its corrected
preservation/exact-snapshot check passes (separate fix commit 9b262b423).
The first native execution attempt exposed the specialization admission gap; after
routing through the shared validator, both authored and Raven native execution pass.
