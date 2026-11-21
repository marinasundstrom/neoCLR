# Generic interface persistence — 2026-11-21

Ports existing local generic interfaces to standard GenericParam variance flags,
InterfaceImpl constructed TypeSpec targets, and instantiated MemberRef calls. No new
metadata extension, Raven language behavior or Runtime Contract setting.

Validation:
- Authored CLR controls execute exact inherited, covariant and contravariant calls.
  Exact snapshots retain bytes and the public variance view retains in/out annotations.
- Authored and Raven consumers execute all three entries in both engines (six native
  entry executions). The Raven source is samples/metadata-forwarding/generic-interfaces/Consumer.rvn.
- Both readers reject reserved variance bits, bare generic interfaces and out-of-scope
  interface arguments. Existing runtime validation owns variance safety and dispatch.
- 101 nominal interpreter tests, 203 C# contract groups and API snapshot check pass.
  Regression validation caught invariant memory-view parameters being represented as
  explicit annotations; preserving the existing empty representation fixes that gap.
- Raven unified main source baseline 8b49fc998; refresh only the metadata DLL in its
  compiler bundle. Both target emission semantics remain unchanged.
- Full-core includes all 263 sources without exclusions. It now reports
  `Self requires an interface method owner`. This identifies the next writer-context
  gap, not successful full-library emission. The default-format switch remains gated.

Imported generic owners, method generics and wider full-core support remain open.
Reference variance remains reference-only; this slice does not introduce boxing or
numeric conversions. Existing Object/ValueType ancestry is unchanged.

Reproduce using the repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-interfaces fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenGenericInterfaces.dll samples/metadata-forwarding/generic-interfaces/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking generic_interfaces
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory and invoke `neoclr --project <copy>`.
