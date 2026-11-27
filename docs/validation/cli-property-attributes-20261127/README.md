# Property attributes — 2026-11-27

The existing PropertyDefinition.CustomAttributes contract now persists through extended
CLI using standard Property/CustomAttribute rows (ECMA-335 II.22.34 and II.22.10).
PropertyMap ownership determines the runtime declaring type; its custom-attribute
collection retains each exact Property token. Accessor MethodDef attributes remain
independent. C# inspection projects immutable collections. No compiler source, Runtime
Contract, public API signature, language semantics or format-default change.

Reuse existing primitive fixed/named and local/imported Int32 enum payload contracts.
Generic-parameter attributes, literal-field attributes and broader payload shapes
remain migration gaps. Full-library/default-format gates remain open.

## Validation

- Authored instance/static properties retain separate Property tokens, imported enum
  arguments7/42, immutable C# collections and exact snapshots. Getter attribute99 is
  retained independently in C# and runtime metadata.
- Nil Property parents, missing enum providers and non-enum substitutes reject.
- Authored consumer returns42 in interpreter and native execution.
- Raven expression-bodied Holder.Type uses an explicit `[property: ...]` retention annotation.
  Full-core compilation preserves DynamicallyAccessedMembers(PublicConstructors),
  value3 and exact snapshots. Main allocates Holder and calls its getter; both engines
  return42. Native execution reports the existing DAM2004 retention-analysis warning.
- API documentation snapshot check passes.

## Reproduction

Use repository SDK environments and CARGO_INCREMENTAL=0. Copy rebuilt metadata DLL/PDB
into Raven's driver before compilation. Copy this directory's saved project to target.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-property-attributes target/cli-property-attributes-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-property-attributes-20261127/RavenPropertyAttributes.rvnproj
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --verify-raven-property-attributes target/cli-property-attributes-20261127/bin/neoclr/RavenPropertyAttributes.dll
cargo test --test cli_nominal_extended ordinary_property_attributes
cargo test -p neoclr-codegen --test linking ordinary_property_attributes
python3 scripts/build-api-docs.py --check
```

Raven execution uses `target/debug/neoclr run` with project output, full core from the
project as both `--module` and `--object-root`, and
`--system target/cli-full-core-qualification-20261126/Seed.neoil`. Interpreter uses
`--execution interpreter --show-result`; native uses `--execution jit` with
`--jit-compiler target/debug/neoclr-codegen` and
`--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Success deliberately exits42.

### Raven attribute-target discrepancy

An unqualified `[DynamicallyAccessedMembers(...)]` on the expression-bodied property
was emitted on both Property and getter MethodDef. C# inspection confirmed the two
targets; native execution rejected the method contract with DAM1001 on get_Type.
Explicit `[property: DynamicallyAccessedMembers(...)]` emits only the Property
annotation. The tested sample uses this explicit target and asserts the absence of
method-level duplicates. Preserve correct metadata and retention validation; the
unqualified-targeting compiler discrepancy is deferred to the agreed Raven integration
handoff, with no compiler source changes in this slice. Reproduce by removing
`property:` from this sample and comparing emitted attribute targets/native execution.
