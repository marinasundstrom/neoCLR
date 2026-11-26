# Return attributes — 2026-11-27

The existing MethodDefinition.ReturnCustomAttributes contract now persists through
extended CLI without a new extension. As in CLI (ECMA-335 II.22.33 Param and II.22.10
CustomAttribute), sequence zero identifies the return value; argument positions start
at one. Reuse the parameter-attribute constructor/payload validation and dependency
catalog. C# snapshots expose immutable return attributes; runtime metadata retains
an exact return Param token on the owning function. No compiler source, Runtime
Contract, language semantics, output default or public API signature changes.

The previous rejection was an implementation gap, not an intended semantic restriction.
Ordinary parameter attributes, nullable markers and return modifiers retain their
existing representations. Field/property/generic-parameter attributes and broader
attribute payload shapes remain separate migration gaps.

## Validation

- Authored return enum value7 and argument enum value42 retain distinct Param rows
  (sequences0/1), imported enum identity, immutable projections and exact snapshot.
- Runtime checks exact return/argument target tokens and enum identity. Missing and
  non-enum providers reject. Main returns42 in interpreter and native execution.
- Raven return DynamicallyAccessedMembers(PublicConstructors) compiles against full
  extended System.Runtime. The C# reader confirms the return attribute/value3 and
  exact snapshot; ServiceType/Main returns42 in both engines.
- Existing ordinary parameter authoring and interpreter regressions pass. API snapshot check passes.
- Native Raven execution emits the existing DAM2004 warning about dynamic-dispatch
  implementation-body retention analysis; successful exit remains42.

## Reproduction

Use repository SDK environments, CARGO_INCREMENTAL=0 and copy the rebuilt metadata
DLL/PDB into Raven's driver before compilation.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-return-attributes target/cli-return-attributes-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-return-attributes-20261127/RavenReturnAttributes.rvnproj
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --verify-raven-return-attributes target/cli-return-attributes-20261127/bin/neoclr/RavenReturnAttributes.dll
cargo test --test cli_nominal_extended ordinary_return_attributes
cargo test -p neoclr-codegen --test linking ordinary_return_attributes
python3 scripts/build-api-docs.py --check
```

Use the saved project from this directory in the target directory. Raven runs use
`target/debug/neoclr run`, the project output, full core from the project as both
`--module` and `--object-root`, and `--system target/cli-full-core-qualification-20261126/Seed.neoil`.
Interpreter uses `--execution interpreter --show-result`; native uses `--execution jit`
with `--jit-compiler target/debug/neoclr-codegen` and
`--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Success deliberately exits42. Full implementation-library/default-format gates remain open.
