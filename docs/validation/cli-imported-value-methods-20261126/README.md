# Imported struct instance calls — 2026-11-26

The extended writer rejected all imported value-instance methods even though the
import API already described their managed receivers and the readers/execution
engines supported the corresponding call. Admit nongeneric concrete struct methods
through ordinary TypeRef-owned MemberRefs with HASTHIS and standard call. Preserve
value-constructor, interface, generic-direct-owner and nested-owner restrictions.
No opcode, type identity, signature or Raven semantic change is introduced.

This applies the existing CLI instance-call/managed-receiver contract, documented in
[the instance-method slice](../cli-instance-20261121/README.md). A value receiver is
an address to initialized storage, not an implicit reference or boxed receiver.
The negative authoring test rejects passing the struct value directly. Earlier
uninitialized field-read and external mutation restrictions remain tested.

The existing imported-value fixture now also exports Number.Read(). Authored
ReadMethod and Raven ImportedValueFields.ReadMethod initialize a local through the
provider factory and invoke Read on that local. All seven authored/Raven fixture
entries return 42 in both engines; authoring and API documentation checks pass. The original direct/addressed and
generic field consumers remain in the focused regression set. A separate native
probe uses production System.Runtime and returns 42 (native-probe.json).

No compiler source or Runtime Contract changes. Compiler Count/Dispose discrepancies,
remaining imported operation combinations, full-library qualification and default
format selection remain open. This does not qualify imported struct constructors,
mutable receiver updates or all generic value methods.

## Reproduction

Use the repository SDK environment and a matching metadata DLL/PDB in Raven's driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-value-fields fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/ValueFieldProvider.dll -o fresh/RavenValueFieldConsumer.dll samples/metadata-forwarding/imported-value-fields/Consumer.rvn
cargo test --test cli_nominal_extended imported_value_field
cargo test -p neoclr-codegen --test linking imported_value_field
python3 scripts/build-api-docs.py --check
```

Copy fresh fixtures into tests/fixtures/cli-imported-value-fields before engine tests.
Rust validation disables incremental compilation after the author-requested cache
cleanup. No website build is required for this host metadata admission change.
