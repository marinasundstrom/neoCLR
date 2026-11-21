# Method-scoped TypeSpec operands — 2026-11-21

The existing Value runtime helpers exposed a prerequisite: their payload type is a
method parameter, but extended TypeSpec admission omitted MVAR. This slice admits a
bare MVAR (0x1e plus compressed ordinal) using standard CLI TypeSpec metadata. It does
not yet encode value.pack/value.is/value.unpack or allocate any extension opcode/bit.

The writer accepts SignatureType.MethodParameter in type-token operands. Both readers
retain the open expression; runtime instruction admission validates the ordinal against
the referencing method's arity and validates declaring-type parameters against its owner.
ldtoken lowering now uses that scoped expression, preserving specialization rather than
bypassing scope validation. Composed TypeSpecs with nested MVAR remain a separate gap.

Evidence:
- Authored generic Echo<T> emits ldtoken T/pop before its existing identity/local flow.
  CLR controls execute Int32, Double and direct instance entries. The native fixture
  explicitly owns Int32/Double primitive declarations because type-token identity needs
  declarations; an initial fixture without them correctly failed at runtime.
- Generic forwarding includes a tuple instantiation using the existing native tuple
  caller. It retains the exact structural payload type while obtaining the type handle.
- Raven's existing configured typeof sample now adds GenericType<T>() and GenericMain().
  Its ordinary and generic typeof entries return 42 in both engines. Runtime TypeOf and
  source-ownership settings are unchanged; compiler source baseline remains unified
  main 8b49fc998 with the matching metadata assembly.
- InvalidTokenScope changes MVAR ordinal zero to one in the TypeSpec of a one-parameter
  method. C# declaration inspection preserves the open expression; runtime executable
  admission rejects its out-of-scope use. Existing malformed generic fixtures remain.

This is a standard metadata prerequisite for Value transport, not completed Value-operation
persistence. The full-core value.pack rejection from cli-nullable-20261121 remains current;
no unchanged full-core rerun is claimed. The overall migration/default-output gates remain.

Reproduce with repository SDK environments:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-methods fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/type-handle-binding/ownership.json -o fresh/RavenTypeHandleBinding.dll samples/metadata-forwarding/type-handle-binding/Handle.rvn samples/metadata-forwarding/type-handle-binding/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking raven_type_handle_binding
cargo test -p neoclr-codegen --test linking cli_generic_method
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Results: 116 nominal interpreter tests, 203 C# contract groups, three native tests
(nine entry executions), and API snapshot validation passed. Existing warnings remain.
