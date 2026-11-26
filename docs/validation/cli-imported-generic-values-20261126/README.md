# Constructed imported struct members — 2026-11-26

Qualify the existing TypeSpec-owned MemberRef path for imported generic struct
construction and instance invocation. No writer, reader, runtime or compiler behavior
is changed by this slice. Cell<T> exposes a constructor taking T and a Read method
returning T. The consumer constructs Cell<Int32>, stores it in a local and invokes
Read through that initialized managed address.

The host authoring test checks that the imported Read MemberRef is owned by a TypeSpec
and retains the open HASTHIS signature `20 00 13 00` (no explicit parameters, VAR 0
result). The constructed owner supplies Int32; no synthetic nominal definition or
closed-result rewrite is introduced. Snapshot round-tripping remains exact. This is
the same ordinary CLI generic-member model already used by
[constructed reference-type imports](../cli-imported-methods-20261126/README.md).

The authored GenericConstructAndRead function and Raven
ImportedValueFields.GenericConstructAndRead extend the existing imported-value fixture.
All eleven authored/Raven fixture entries return 42 in both execution engines.
Authoring, exact snapshot round-trip and the TypeSpec/open-VAR assertions pass. Existing malformed managed-receiver, uninitialized
field-read and external field-write rejection remains in the authoring checks.
This bounded qualification does not establish every generic constraint, receiver
mutation, nested type, interface dispatch or cross-dependency signature combination.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in the Raven driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-value-fields fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/ValueFieldProvider.dll -o fresh/RavenValueFieldConsumer.dll samples/metadata-forwarding/imported-value-fields/Consumer.rvn
cargo test --test cli_nominal_extended imported_value_field
cargo test -p neoclr-codegen --test linking imported_value_field
```

Copy the fresh fixtures before engine tests. Rust validation uses CARGO_INCREMENTAL=0.
No public API, Runtime Contract or website feature change. Full dependent-library,
default-format and compiler Count/Dispose integration gates remain open.
