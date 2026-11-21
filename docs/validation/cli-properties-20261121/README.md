# Extended CLI property persistence — 2026-11-21

Property, PropertyMap and MethodSemantics tables now persist existing value/index
signatures and accessor associations. Readers validate ownership, ranges, complete
coverage, accessor reuse, flags, staticness and signature compatibility. Runtime
Property origin tokens are retained. Accessors still execute as ordinary methods.

## Validation

- 203/203 C# metadata groups pass. Primitive static/read-only and instance read/write
  properties pass actual .NET reflection with both ordinary and extended images.
  Extended facade tests preserve class, struct and interface properties plus a
  structural tuple indexer. These extended declarations pass runtime verification.
- 13 CLI loader and 20 extended nominal tests pass. C# and Raven property setter/getter
  execution returns 42. Runtime descriptors retain staticness, getter/setter references
  and Property tokens. Malformed map owners/ranges, flags, semantics tags, methods,
  associations, staticness and value signatures reject before execution.
- One native macOS ARM64 test executes the saved C# and Raven images, both returning
  42, with the explicit existing synthetic core. Structural indexers and interface/
  struct descriptors are validated, but this native sample executes the class's
  Int32 property. It does not establish generic or external member-import support.
- A final range review added explicit rejection of empty PropertyMap ranges. Focused
  C# authoring/mutation and Rust mutation checks pass after that addition. The previous
  successful execution and unaffected suites are reused; no broader rerun was needed.
- Raven sample emits without diagnostics using the existing compiler and matching
  metadata DLL. No compiler source/Runtime Contract change. Source reference is the
  2026-11-14 native System.Runtime bundle; execution uses the test core, not that bundle.
- Full System.Runtime now passes the HebrewCalendar declaration guard and stops at
  `extended CLI type System.SByte is outside the supported nominal profile`. No output
  or full-core execution is claimed. The same actual 263-source project and ownership
  manifest from cli-project-20261121 is used.
- API reference/source fingerprint check passes. Manual reference, XML comments,
  roadmap, compiler integration docs and website feature content updated. No website build.

Init-only setters, property custom attributes, nonzero Property flags and Other
semantics still reject, as do otherwise unsupported generic/core declarations and
member imports. These are migration gaps, not new property semantics. Standard CLI
structure is used rather than a custom property payload; structural types use the
existing signature extensions. Primary .NET comparison and references are recorded
in ../../design/extended-cli-v1.md#property-tables-and-accessor-associations-2026-11-21.

## Reproduction and revisions

Base neoCLR a07cf7ba7; Raven main 313e624e3. The compiler binary is reused from the
source-root slice (built on 1bd81e786; subsequent Raven changes are documentation only).
Its metadata DLL was replaced by this slice's build. The saved Raven image predates
additional C# table-count validation, which does not change its emission; the full-core
attempt used that validation. Final XML and formatting edits do not change behavior.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/property-authoring
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenProperties.dll samples/metadata-forwarding/Properties.rvn
cargo test --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_properties_execute_natively
python3 scripts/build-api-docs.py --check
```

Use the repository .NET and Xcode SDK/toolchain environment. Saved test fixture bytes
are those executed by both engines; final authoring reruns may have a different MVID.
