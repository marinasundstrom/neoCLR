# Ordinary field attributes — 2026-11-27

Native TypeAttributes already carries instance/static field attributes on the declaring
type, distinguished by Field tokens. Extended CLI now preserves that existing contract
using Field/CustomAttribute rows (ECMA-335 II.22.9 and II.22.10), without new #Nex tags.
C# inspection projects immutable FieldDefinition.CustomAttributes. Runtime loading
retains field target tokens on the declaring type and validates imported enum providers.
No compiler source, Runtime Contract, language semantics or format-default change.

Literal-field attributes are also unsupported in the existing native writer. They
remain outside this slice; the extended writer now explicitly rejects enum-member
attributes instead of silently dropping them. Property/generic-parameter attributes
and broader payload shapes remain separate migration work.

## Validation

- Authored instance/static fields preserve distinct Field tokens and imported enum
  arguments7/42, immutable C# collections and exact extended snapshots.
- Nil Field parents and missing/non-enum providers reject; an enum-member attribute rejects explicitly.
- Authored consumer returns42 in interpreter and native execution.
- Raven Holder.Type has DynamicallyAccessedMembers(PublicConstructors). Its full-core
  build preserves that field attribute/value3 in C# inspection and exact snapshots.
  Main allocates Holder, reads its TypeInfo field and returns42 in both engines.
- API documentation snapshot check passes. Existing compiler/runtime warnings are
  not new semantics; native Raven execution reports DAM2004 retention-analysis limits.

## Reproduction

Use repository SDK environments and CARGO_INCREMENTAL=0. Copy rebuilt metadata DLL/PDB
into Raven's driver before compilation. Copy the saved project into the target directory.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-field-attributes target/cli-field-attributes-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-field-attributes-20261127/RavenFieldAttributes.rvnproj
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --verify-raven-field-attributes target/cli-field-attributes-20261127/bin/neoclr/RavenFieldAttributes.dll
cargo test --test cli_nominal_extended ordinary_field_attributes
cargo test -p neoclr-codegen --test linking ordinary_field_attributes
python3 scripts/build-api-docs.py --check
```

Raven execution uses `target/debug/neoclr run` with project output, the full core from
the project as both `--module` and `--object-root`, and
`--system target/cli-full-core-qualification-20261126/Seed.neoil`. Interpreter uses
`--execution interpreter --show-result`; native uses `--execution jit` with
`--jit-compiler target/debug/neoclr-codegen` and
`--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Success deliberately exits42. Full-library/default-format gates remain open.
