# Generic method persistence — 2026-11-21

Existing unconstrained generic functions and direct instance methods now persist using
standard GenericParam (method owner), MVAR signatures and MethodSpec rows. GenericParam
rows sort by the coded TypeOrMethodDef owner across both owner kinds. No new extension
bit, attribute convention, Runtime Contract option or source-language semantics.
This reuses the CLI generic-method structure and existing neoCLR specialization contract;
see [the existing method design](../../design/generic-function-methods.md).

Coverage: method-parameter locals, forwarding an open method parameter, Int32 and Double
instantiations, direct instance calls on a nongeneric class, and structural tuple arguments
using the existing tuple signature encoding. Installed .NET executes the three ordinary
CLI authored entry points as controls. C# snapshots preserve bytes and expose generic
arity/names. Both metadata readers reject malformed owners, MVAR ordinals, MethodSpec
arity and nongeneric targets. Runtime body resolution checks instantiation scope.

The Raven sample uses unified main compiler source baseline 8b49fc998 with the matching
updated metadata library. No Raven compiler source or .NET target changes. The host tuple
consumer uses the existing native format to construct/deconstruct the tuple; the authored
and Raven extended libraries forward it through generic methods. This does not claim
extended tuple construction or Raven pattern-assignment emission support.

Remaining gaps: imported generic methods, constructed generic method owners, generic
virtual dispatch, method constraints and generic callback binding. Tuple construction
(`tuple.new`) and Raven positional-pattern assignment remain unsupported extended paths.
The full 263-source class-library project now advances past `call.generic` and rejects
`fail`. This is progress, not full-library qualification; default-format migration stays gated.
Native math-service binding remains a separate gap. Attribute-based annotations remain
unchanged; optional metadata redesign is deferred until after porting.

Reproduce with repository SDK environments:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-methods fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenGenericMethods.dll samples/metadata-forwarding/generic-methods/Consumer.rvn
cargo test --test cli_nominal_extended generic_method
cargo test -p neoclr-codegen --test linking cli_generic_method
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Validation results: 109 nominal tests passed before adding the two focused structural/
malformed cases; all four generic-method tests then passed. Two native tests executed
seven entries (including both tuple forwarders). All 203 C# contract groups passed;
the final generic fixture and CLR controls passed again after tightening constructor
validation. API snapshot validation passed. Existing unrelated warnings remain.
Five focused CLI decoder tests also pass, including MethodSpec operand admission.
