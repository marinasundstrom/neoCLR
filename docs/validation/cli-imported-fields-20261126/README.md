# Imported field-member persistence — 2026-11-26

Extended CLI now persists existing imported field load/store authoring as ordinary
ldfld/stfld or ldsfld/stsfld with FIELD MemberRefs. Nongeneric owners use TypeRef;
constructed generic owners use TypeSpec and preserve the open VAR field signature.
No extension bit, new instruction, Raven source semantic or Runtime Contract change.
This follows the existing local field encoding and ECMA-335 II.22.25 MemberRef,
II.23.2.4 field signatures and III field instructions. Research is reused from the
[extended encoding](../../design/extended-cli-v1.md).

The metadata API admits extended snapshots for imported generic reference-class
fields. The C# reader validates the owner/signature scope and preserves the reference;
it does not fabricate a FieldDef. Runtime declaration resolution checks the exact
assembly/type, declared field name, public access and open signature. Local nominal
constituents in provider signatures are compared in their provider scope. It retains
the provider's actual layout ordinal, including inherited offsets, instead of using
the consumer MemberRef row as an ordinal. Opcode kind and readonly writes are checked
before lowering, including unreachable instructions.

The authored provider has private padding before Holder<T>.Item, a nominal Link
field, and a separate nongeneric static field. The consumer allocates Holder<int>,
reads Link, writes/reads Item, and writes/reads the static field, returning 42.
The C# check asserts the TypeSpec parent and exact FIELD VAR signature, and exact
snapshot round-tripping. Mutated providers test private access, signature mismatch,
readonly stores and static/instance opcode mismatch. Both authored and Raven consumers
return 42 in interpreter and native execution. The Raven sample imports the separately
emitted provider; compiler source is unchanged.

This qualifies reference-class owners. Importing fields from extended value-type
snapshots remains outside the public importer profile; native value-owner restrictions
are preserved. Address authoring, broader inherited-owner lookup and complete dependent
library execution are not claimed. The separate Count finality compiler discrepancy
remains for integration; the default output format is unchanged.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in the Raven driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-fields tests/fixtures/cli-imported-fields
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-imported-fields/FieldProvider.dll -o fresh/RavenFieldConsumer.dll samples/metadata-forwarding/imported-fields/Consumer.rvn
cargo test --test cli_nominal_extended field
cargo test -p neoclr-codegen --test linking field
python3 scripts/build-api-docs.py --check
```

Copy the fresh Raven image to the matching fixture before running engine tests.
The retained logs and hashes identify the tested images. No website build: host API
reference changes are documented manually and validated with the snapshot check.
