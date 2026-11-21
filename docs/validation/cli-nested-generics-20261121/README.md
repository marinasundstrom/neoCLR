# Nested generic persistence — 2026-11-21

Standard NestedClass, GenericParam, VAR and GENERICINST now carry existing explicit
nested class/struct scopes. No extension bit or section is added. ECMA-335 I.10.7.1–2
and II.9 underpin this mapping; see the extended CLI design's existing generic scope
research. The host API retains its existing complete-scope arity naming convention;
it does not introduce implicit source capture or change runtime type semantics.

Validation:
- Authored generic owner/private field access through a nested generic class returns 42
  in CLR controls and both neoCLR engines. Distinct enclosing arities remain distinct.
- Three-level nested generic struct metadata preserves complete scope and ownership.
  A nongeneric nested declaration cannot implicitly use the owner's parameter.
- Immutable C# snapshots retain exact bytes and loaded generic/declaring-type views.
- Runtime validation accepts the exact enclosing arity and rejects wrong arities,
  unrelated names and skipped lexical levels. Native specialization retains that mapping.
- Raven nested generic struct storage/read returns 42 in both engines. The source sample
  is samples/metadata-forwarding/nested-generics/Consumer.rvn.
- 203 C# metadata contract groups, 90 nominal interpreter tests, seven nested-type tests,
  two focused native tests and API snapshot validation pass (adjacent logs).
- Compiler source baseline is Raven 8b49fc998 on unified main; metadata DLL refreshed
  from this slice. No compiler source or Runtime Contract configuration changes.
- All 263 core sources attempted with the attached project; current first error is
  Ptr<T>.pointer storage admission. Full-core qualification and default switch stay open.

The deferred directory retains the ordinary nested-class capture reproducer and both
native/extended diagnostics. Raven rejects this at SourceTypePlan before persistence
in both formats. Extending ordinary capture is deferred under the port-first scope;
this does not qualify all nested generic source shapes.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nested-generics fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenNestedGenerics.dll samples/metadata-forwarding/nested-generics/Consumer.rvn
cargo test --test cli_nominal_extended --test nested_types
cargo test -p neoclr-codegen --test linking nested_generics
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj to a fresh directory and invoke `neoclr --project <copy>`.
No source files are excluded; first-error progression is not whole-library qualification.
