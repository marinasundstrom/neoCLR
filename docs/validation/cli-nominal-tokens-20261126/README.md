# Nominal ldtoken persistence — 2026-11-26

Ordinary TypeDef and supported TypeRef operands complement existing TypeSpecs.
No new opcode or metadata extension. Canonical System.Void keeps its existing unit
binding and Object/ValueType ancestry; raw VOID still denotes no method result.

Validation on neoCLR main with Raven main b8a16222e and the matching local metadata
DLL (no compiler implementation changes):

- C# authoring checks TypeDef/TypeRef/TypeSpec operand tables, exact immutable snapshot
  roundtrip and ordinary CLR execution of nominal token bodies in both ordinary and
  extended images. The fixture emits seven handles: unit, Int32, class, struct,
  imported Object, open generic definition and constructed generic.
- Three interpreter tests pass. Seven handles have distinct definition identities;
  the open generic definition retains its descriptive generic parameter. Missing
  TypeDef/TypeRef rows and the physical `<Module>` row reject during decoding.
- Raven source compiles and four entry points return 42: unit, class, struct and
  constructed-generic typeof. The explicit TypeOf adapter stores the handle in a
  descriptor field; the sample uses existing unit/nativePrimitives/TypeOf ownership.
- One native test passes the authored Main and all four Raven entries. Main evaluates
  all seven authored handles; interpreter assertions additionally inspect identities.
- API source/reference fingerprint validation passes. Manual host API documentation
  was updated; no guest API signatures changed and no website build was necessary.

The Raven fixture retains the existing minimal CoreProbe bootstrap setup. An initial
attempt to add an imported-object Raven entry also selected RavenObjectRoot2, requiring
a separate CoreProbe ValueType provider that the minimal fixture does not supply.
This combined bootstrap setup is not qualified here. The final Raven sample stays
within the existing source-owned handle fixture contract; authored TypeRef coverage
checks imported Object. This is not a new language/import restriction.

Full source-core emission advances to:

```
extended boxing operand requires value storage or a generic parameter: FunctionReflection.Invoke: object.unbox ReturnType<!!0>.
```

This is the next persistence gap, not a successful full-core build. Full-library
execution, default-format switching and the earlier compound generic-pattern/equality
compiler repro remain open. Imported generic/nested tokens are still outside the
current writer profile. No runtime type-system redesign in this slice.

Reproduce using the repository SDK environment and a fresh output directory:

```sh
mkdir -p fresh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal-tokens fresh
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/nominal-tokens/ownership.json -o fresh/RavenNominalTokens.dll samples/metadata-forwarding/nominal-tokens/Handle.rvn samples/metadata-forwarding/nominal-tokens/Consumer.rvn
cargo test --test cli_nominal_extended nominal_type_tokens
cargo test -p neoclr-codegen --test linking nominal_type_tokens
python3 scripts/build-api-docs.py --check
```

Copy regenerated images into `tests/fixtures/cli-nominal-tokens` before Rust tests.
The full-core attempt uses `target/cli-method-bounds-20261121/full-core/full-core.rvnproj`
with all source inputs, as in the preceding slices; only the final error is retained.
See adjacent logs and provenance for this slice's results.
