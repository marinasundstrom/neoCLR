# Generic-parameter attributes — 2026-11-27

The existing TypeDefinition/MethodDefinition.GetGenericParameterCustomAttributes contract
now persists through extended CLI using standard GenericParam/CustomAttribute rows
(ECMA-335 II.22.20 and II.22.10). Previously the extended writer silently omitted these
attributes. This fixes data loss without introducing a metadata extension or changing
Raven semantics. Existing native metadata preserves the same owner/token relationship.

C# snapshots project immutable collections by owner and parameter ordinal. Runtime
metadata retains the exact GenericParam token on the owning type or function. Type and
method parameters with the same ordinal remain distinct. Payload and imported-enum
validation reuse the existing attribute contract. No compiler source, Runtime Contract,
public API signature or format-default change. Literal-field attributes and broader
attribute payload shapes remain migration gaps; full-library/default-format gates remain open.

## Validation

- Authored type/method generic parameters retain imported enum arguments7/42 and distinct
  owner tokens. Immutable collections and exact snapshots pass.
- Nil GenericParam parents, missing providers and non-enum substitutes reject.
- Authored Main calls a constructed generic function and returns42 in both engines.
- Raven declares annotated Holder<T> and ServiceType<T>, constructs Holder<Service>'s
  type descriptor and calls ServiceType<Service>. C# inspection confirms both
  DynamicallyAccessedMembers(PublicConstructors) annotations/value3 and exact snapshots.
  Full-core interpreter and native execution return42. Native reports the existing
  DAM2004 dynamic-dispatch retention-analysis warning.
- API documentation snapshot check passes.

## Reproduction

Use repository SDK environments and CARGO_INCREMENTAL=0. Copy rebuilt metadata DLL/PDB
into Raven's driver before compilation, and the saved project into the target directory.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-parameter-attributes target/cli-generic-parameter-attributes-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-generic-parameter-attributes-20261127/RavenGenericParameterAttributes.rvnproj
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --verify-raven-generic-parameter-attributes target/cli-generic-parameter-attributes-20261127/bin/neoclr/RavenGenericParameterAttributes.dll
cargo test --test cli_nominal_extended generic_parameter_attributes
cargo test -p neoclr-codegen --test linking generic_parameter_attributes
python3 scripts/build-api-docs.py --check
```

Run Raven output using `target/debug/neoclr run`, the project's full core as both
`--module` and `--object-root`, and
`--system target/cli-full-core-qualification-20261126/Seed.neoil`. Interpreter uses
`--execution interpreter --show-result`; native uses `--execution jit` with
`--jit-compiler target/debug/neoclr-codegen` and
`--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Success deliberately exits42.
