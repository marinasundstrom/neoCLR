# Imported constructed member calls — 2026-11-26

Extended output now persists nongeneric methods on imported constructed nominal
owners with a TypeSpec-owned MemberRef. The owner carries the constructed arguments;
the method signature retains declaration-scope VARs. Both immutable imports and
explicitly authored callable references (used by Raven) use the same encoding.
No new extension feature, opcode, source semantics or Runtime Contract is introduced.

The C# reader validates signature scope and retains the MemberRef; dependency member
resolution remains a loading/linking responsibility. The runtime decodes the open
signature, substitutes owner arguments and creates its existing exact-scoped function
reference. Existing linking validates the provider method. Imported generic class
constructors use ordinary newobj, followed by ordinary direct instance calls.

The authored check asserts the actual MemberRef signature and TypeSpec parent,
round-trips the image and generates a provider and consumer. A Raven consumer calls
Operations<int>.Identity(42), allocates Operations<int> and calls Echo(42). Both
consumers return 42 in both engines. A mutated missing method exercises provider
member resolution. See the test logs in this directory.

The isolated ArrayList<int>.Capacity probe from cli-property-import-20261126 now
compiles, passing the previous local-only constructed-member writer gate. The
separate Count/interface-accessor finality compiler discrepancy remains for handoff.
Imported generic fields, constructed generic methods (MethodSpec), imported virtual
or interface dispatch and nested owners are not qualified by this slice. These are
remaining migration gaps, not new platform semantic restrictions.

Encoding follows ECMA-335 Partition II MemberRefParent/TypeSpec and generic owner
signature substitution, as already used by local constructed calls:
https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf

## Reproduction

Use the repository SDK environment and copy matching metadata DLL/PDB to the Raven
driver before compilation. Runtime tests use the selected-core harness.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-constructed-methods target/cli-imported-methods-20261126
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-imported-methods/ConstructedProvider.dll -o fresh/RavenConstructedConsumer.dll samples/metadata-forwarding/imported-methods/Consumer.rvn
cargo test --test cli_nominal_extended imported_constructed_method
cargo test -p neoclr-codegen --test linking imported_constructed_methods
python3 scripts/build-api-docs.py --check
```

The full-core Capacity load set passes typed-stack/control-flow verification for
2,970 IL functions. The command and outcome are in capacity-verification.txt.
No compiler source changes or website build. Full dependent-library and default-format
qualification remain open.
