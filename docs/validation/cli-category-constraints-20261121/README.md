# Generic category constraints — 2026-11-21

The existing reference/value/default-constructor constraints persist as standard
GenericParam flags 4/8/16, including valid combinations. The C# snapshot exposes the
original SpecialConstraints mapping; Rust decoding populates existing GenericConstraint
values. Linking/verification enforces the existing runtime semantics. Object/ValueType
ancestry and structural-type eligibility are unchanged.

Comparison: [.NET GenericParameterAttributes](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.genericparameterattributes?view=net-10.0).
No extension is needed for these flags. Host FunctionType value 32 must not be cast
into persisted flags: current .NET assigns 32 to AllowByRefLike. Both remain unsupported
in this bounded extended profile. Function constraints need an explicit future encoding.
Nominal bounds, generic interfaces, method constraints and imported generic owners remain gaps.

Validation covers:
- Exact C# snapshot and category mapping.
- Four authored closed-type invocations returning 42 on .NET and both neoCLR engines:
  value + constructor, reference, constructor, reference + constructor.
- CLR rejects incompatible type arguments. Both metadata readers reject contradictory
  flags and unsupported bit 32. Runtime rejects reference, value and constructor
  requirements violated by patched closed uses.
- Raven emits the same four categories, running in both engines. Compiler source is
  unchanged from unified main 8b49fc998; the compiler bundle refreshes the metadata DLL.
- 87 nominal interpreter tests, two focused native tests (eight entry executions),
  and 203 C# metadata contract groups pass. Additional patched-constraint reruns and
  the API snapshot check are retained alongside those logs.
- Full core uses all 263 existing sources and unchanged Runtime Contracts. Its first
  diagnostic is RuntimeMemberInfo closed-hierarchy admission (full-core.txt); first-error order does not qualify remaining
  declarations or the full library. Extended CLI remains opt-in.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-category-constraints fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenCategoryConstraints.dll samples/metadata-forwarding/category-constraints/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking category_constraints
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory and invoke the same compiler with
`neoclr --project <copy>` to repeat the full-library admission attempt.
