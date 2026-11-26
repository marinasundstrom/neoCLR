# Imported generic signatures — 2026-11-26

Development slice: emit ordinary CLI GENERICINST with an AssemblyRef-scoped TypeRef
for a top-level imported generic class or struct. Both readers validate the generic
arity suffix, argument count and class/value category. Runtime dependency resolution
uses the exact assembly identity and metadata name (including arity); executable types
retain the existing scoped runtime name and ordered arguments. No new #Nex feature,
structural opcode or language semantic is introduced.

The C# reader retains category expectations for later resolution and preserves snapshot
bytes. The runtime requires a selected provider and validates its actual declaration.
Literal-null adaptation and reference comparisons can classify resolved imported
reference constructions using that declaration, rather than guessing from a name.

Validation covers raw standard signature bytes, class/struct introspection, exact
snapshot round-trip, malformed argument counts/category disagreement, dependency order
and missing-provider rejection. Authored and Raven nullable Box<int> forwarding consumers
return 42 in interpreter and native execution. Struct signature decoding is covered;
this slice does not qualify generic struct construction or member execution.

The Raven sample is samples/metadata-forwarding/imported-generics/Consumer.rvn. Its
nullable annotations use the existing compiler contract; no nullability format change.
Compiler source and Runtime Contract configuration are unchanged. The known imported
interface-property finality discrepancy remains for the requested compiler integration
handoff. Imported generic fields, member calls, nested imported types and general
constructed type-token operations remain follow-up work, not new semantic restrictions.

This follows ECMA-335 Partition II's GENERICINST/TypeDefOrRefEncoded signatures:
https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf

## Reproduction

Use repository SDK environment and matching metadata DLL/PDB in the Raven driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-generic-signatures target/cli-imported-generics-20261126
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-imported-generics/GenericProvider.dll -o fresh/RavenGenericForward.dll samples/metadata-forwarding/imported-generics/Consumer.rvn
cargo test --test cli_nominal_extended imported_generic
cargo test -p neoclr-codegen --test linking imported_generic_signature_forwarding_executes_natively
dotnet tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll --extended-imported-signatures fresh/regression
python3 scripts/build-api-docs.py --check
```

Fixtures are produced by the C# check and the Raven command; native tests use the
existing selected-core test harness. No website build is required for this persistence
change. This is bounded migration evidence, not full dependent-library qualification.

The isolated Capacity.rvn probe from the preceding property-import evidence now
passes signature writing and reports `extended constructed method requires a local
nongeneric method`. Imported constructed member calls are the next writer/reader
slice. The test provider targets System.Runtime 1.0.0.0 to match the selected Raven
core; an earlier test-only 10.0 identity mismatch was corrected rather than relaxing
exact assembly binding.

The focused null-flow suite has two passing cases and one pre-existing failing
expectation: literal-null branching followed by reading a reference local
(`[20, 44, 0, 6, 42]`). The same test fails against unchanged HEAD nominal.rs;
null-baseline.txt records that control. This slice preserves the expectation for a
separate investigation. New imported-generic interpreter and native checks pass.
