# Intrinsic String construction and starg — 2026-11-21

Standard starg/starg.s now map to existing argument-slot storage. Explicit runtime
String bindings admit their existing constructor/receiver-slot contract and direct
Object base constructor call. No execution-engine or Raven semantic change.
See [the format contract](../../design/extended-cli-v1.md).

## Validation

- Raven samples/metadata-forwarding/string-construction/String.rvn compiles with the
  adjacent explicit bootstrap ownership manifest. Its constructor assigns intrinsic
  m_value, emitting starg 0. StringMain returns 42 in interpreter and native ARM64.
  Interpreter Roundtrip also retains the exact decomposed accent and emoji text.
- Authored String constructor metadata retains exact snapshot bytes and returns the
  same text in the interpreter. String remains a runtime storage binding with Object
  ancestry, not a newly allocated record field layout.
- A separate ordinary CLI argument-store control returns 42 in both engines and on
  .NET from the same extended PE. A patched starg.s form also executes in both engines.
  Invalid argument indices reject in runtime admission; decoder tests cover both
  widths and truncation. The native String test checks construction/execution, while
  exact Unicode return content is checked by the interpreter.
- All 79 nominal metadata tests, 203 C# groups and decoder/API checks pass. The two
  focused native tests execute Raven String construction and both argument-store forms.
- Full core includes all 263 source files with unchanged configuration. This attempt
  reports System.Runtime.Value declaration admission. First-error ordering varies;
  the observation does not prove all other declarations now pass. No sources excluded.

The .NET comparison applies to ordinary starg behavior. Intrinsic neoCLR String uses
its existing UTF-8 receiver-slot contract and native verified factory projection;
we do not claim an arbitrary CLR System.String-named class behaves the same way.
Chained String constructors remain outside that native projection. Other primitive
constructors/reference-owner constructors/type initializers remain unsupported.
Constraints, remaining bodies/imports and full-core/default-format gates remain open.

Raven compiler source is 5cadb9164 on unified main with the refreshed metadata DLL.
Runtime Contract settings are unchanged. The bootstrap sample uses the established
m_value ownership convention; its ownership manifest is part of the sample. Logs,
full-core project and final fixture checksums are retained.

## Reproduction

Use the repository .NET/Xcode SDK environments and fresh Raven output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-string-construction fresh/authored
dotnet target/cli-string-construction-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/string-construction/ownership.json -o fresh/RavenStringConstruction.dll samples/metadata-forwarding/string-construction/String.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking string_construction
cargo test -p neoclr-codegen --test linking argument_stores
cargo test --lib cil::argument_store_tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj to a fresh directory and use `neoclr --project <copy>` for the
full-core attempt. Publication and default-format selection are unchanged.
