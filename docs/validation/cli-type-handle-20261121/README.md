# RuntimeTypeHandle persistence — 2026-11-21

Existing required primitive-binding section (feature 0x100) gains kind 0x83 for
canonical System.RuntimeTypeHandle. Standard value TypeDef ancestry and VALUETYPE
signatures remain authoritative. Older readers reject unknown kinds. See the extended
CLI design entry for mapping and scope; no new public semantics or introspection API.

Validation:
- Authored ldtoken(Int32) passes through handle-returning functions, a constructor,
  field storage and another return. Both engines execute Main and return 42.
- Interpreter compares Token() with a guest-only Roundtrip() to prove descriptor
  identity survives storage. Host reinjection remains rejected by the existing rule.
- Exact immutable snapshots retain bytes; NativePrimitive and raw VALUETYPE field
  signatures retain the binding. Wrong kind/flags and missing binding reject.
- CLR loads the nominal image; it does not execute this locally owned intrinsic handle
  contract. CLR core RuntimeTypeHandle identity differs from the test-owned definition.
- Raven typeof(int).Number returns 42 in both engines via explicit Runtime TypeOf
  configuration. Descriptor stores the handle. Source ownership supplies the actual
  Int32 declaration so token identities are resolved, not invented by a test seed.
- Compiler source Raven 8b49fc998 on unified main, refreshed metadata DLL. No compiler
  source changes. The sample's manifest records primitive ownership and TypeOf contract.
- 203 C# metadata groups, two focused interpreter tests, two native tests and API
  snapshot check pass; adjacent logs retain evidence.
- All 263 full-core sources attempted: next diagnostic is ContextError<T> generic
  nominal constraints. Defaults, general token operands, imported handle bindings,
  full-core qualification and default-format switching remain open.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-type-handle fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/type-handle-binding/ownership.json -o fresh/RavenTypeHandleBinding.dll samples/metadata-forwarding/type-handle-binding/Handle.rvn samples/metadata-forwarding/type-handle-binding/Consumer.rvn
cargo test --test cli_nominal_extended type_handle_binding
cargo test -p neoclr-codegen --test linking type_handle_binding
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj to a fresh directory and invoke `neoclr --project <copy>`.
No source exclusions; first-error progression does not prove complete core support.
