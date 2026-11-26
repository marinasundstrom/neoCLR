# Imported value-type field reads — 2026-11-26

The public field importer now admits value-type definitions from extended CLI
snapshots, including constructed generic struct owners. This removes the remaining
native-snapshot-only gate for those definitions. Existing FIELD MemberRefs, TypeRef /
TypeSpec ownership and runtime dependency/layout validation already carry the contract;
no instruction, extension feature, runtime or compiler source change is needed.

The provider creates Number with Value = 42 and Cell<int> with Item = 42, using local
value constructors. The authored consumer reads a returned value directly, reads an
initialized local through its address, and reads the generic struct field. The Raven
consumer stores returned values in locals and reads the same public fields. The engine
tests require 42 for each entry. Metadata checks also require exact snapshot round-trip
and rejection of an uninitialized addressed read and an external value-field store.

The native contract already supports field reads from value or initialized addressed
receivers. External value-field writes remain rejected by authoring, as before. This is
an existing support gap versus .NET field mutation, not a new language semantic rule;
this persistence slice does not redesign that contract. Static-field behavior is
unchanged. Research/mapping: ECMA-335 FIELD signatures and ldfld, as recorded in the
[preceding field slice](../cli-imported-fields-20261126/README.md).

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in the Raven driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-value-fields tests/fixtures/cli-imported-value-fields
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-imported-value-fields/ValueFieldProvider.dll -o fresh/RavenValueFieldConsumer.dll samples/metadata-forwarding/imported-value-fields/Consumer.rvn
cargo test --test cli_nominal_extended imported_value_field
cargo test -p neoclr-codegen --test linking imported_value_field
python3 scripts/build-api-docs.py --check
```

Copy the fresh Raven output to the fixture before engine tests. Retained artifacts
record the tested revisions and hashes. No Raven source or Runtime Contract change;
complete dependent-library qualification, broader dispatch and default-format migration
remain open. No website build for this host metadata admission change.
