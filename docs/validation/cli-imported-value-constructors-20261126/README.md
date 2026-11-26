# Imported struct construction — 2026-11-26

The extended writer still rejected imported struct constructors after ordinary struct
instance calls were qualified. Remove that remaining value-owner gate for nongeneric
concrete constructors. Import validation retains the existing public instance, void,
special-name and nongeneric constructor contract. TypeRef-owned .ctor MemberRefs and
standard newobj flow through the existing C# reader, Rust reader and runtime resolution.
No metadata schema or runtime semantics change is needed.

This uses CLI value-construction semantics: newobj supplies initialized construction
storage, invokes the constructor and produces the value. It does not turn a struct
into an object reference. The semantic and signature validation follows the existing
[imported constructor qualification](../cli-imported-constructors-20261126/README.md),
whose malformed instance/return-signature rejection remains applicable. Interface,
abstract, direct generic-owner and nested-owner restrictions remain unchanged.

The imported-value fixture now contains an authored Construct function and Raven
ImportedValueFields.Construct; both construct Example.Number(42) from another assembly
and read its Value field. They extend the existing direct/addressed/generic field
and managed-receiver method cases. All nine authored/Raven entries return 42 in both
engines. Authoring/snapshot/negative receiver checks and the API snapshot check pass.
No compiler source or Runtime Contract change.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in the Raven driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-value-fields fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/ValueFieldProvider.dll -o fresh/RavenValueFieldConsumer.dll samples/metadata-forwarding/imported-value-fields/Consumer.rvn
cargo test --test cli_nominal_extended imported_value_field
cargo test -p neoclr-codegen --test linking imported_value_field
python3 scripts/build-api-docs.py --check
```

Copy fresh fixtures before engine tests. Rust checks use CARGO_INCREMENTAL=0 to limit
cache accumulation. Full dependent-library qualification, remaining import combinations,
compiler Count/Dispose discrepancies and default-format selection remain open. Public
host API documentation is updated; no website build is required for this admission fix.
