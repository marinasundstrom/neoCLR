# Generic interface MethodSpec calls — 2026-11-26

Logging abstractions previously reached unsupported `call.virtual.generic` persistence.
Emit the existing operation with standard callvirt and a local MethodSpec, reusing direct
generic call instantiation encoding. The reader resolves that token and keeps the same
reference-owner, instance and nonconstructor checks. No opcode extension, semantic
redesign, compiler change or Runtime Contract change is introduced.

## Qualification

- Authored interface Apply<T>, implementation and Forward<T> exercise concrete and
  forwarded MVAR instantiations. Raw assertions check callvirt/MethodSpec and the open
  instantiation blob `0a 01 1e 00`. Snapshot roundtrip is exact.
- Ordinary CLR executes direct/forwarded calls to42 and throws NullReferenceException
  for the null receiver, establishing the comparison for this persisted form.
- Interpreter and native each execute direct/forwarded calls to42 and report the existing
  NullReference fault for a null receiver. A forged callvirt pointing to a static generic
  MethodSpec is rejected by runtime decoding.
- Raven `samples/metadata-forwarding/generic-virtual/Consumer.rvn` compiles with the full
  extended System.Runtime and Runtime Contract and returns42 in both engines. The small
  core fixture lacks an explicit Self contract needed for interface declarations; using
  the configured full-core project preserves Raven's existing requirements.
- Native Raven execution emits existing DAM2004 (dynamic-dispatch bodies are not analyzed
  for reflection retention). No reflection behavior is claimed by this sample.
- Complete Logging.Abstractions source project emits. This does not qualify its full
  runtime behavior or implementation/provider libraries.
- API snapshot check passes. No website build is required for the metadata host change.

This slice covers local generic interface methods on nongeneric owners. Imported generic
methods, constructed generic method owners and other unqualified combinations remain
migration work. Full-library/default-format gates stay open.

## Reproduction

Use repository SDK environment and CARGO_INCREMENTAL=0. Refresh matching fixtures before
Rust tests; copy rebuilt metadata DLL/PDB into Raven's driver before compiling Raven.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-virtual fresh
cargo test --test cli_nominal_extended generic_virtual_methodspec
cargo test -p neoclr-codegen --test linking generic_virtual_methodspec
python3 scripts/build-api-docs.py --check
```

The saved project records exact Raven source/core/contract paths. Compile its target copy
with `rvnc.dll neoclr --project target/cli-generic-virtual-20261126/RavenGenericVirtual.rvnproj`.
Run its `bin/neoclr/RavenGenericVirtual.dll` with `target/debug/neoclr run`, supplying
`--module` and `--object-root` as `target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll`
and `--system target/cli-full-core-qualification-20261126/Seed.neoil`.
Use `--execution interpreter --show-result`, or `--execution jit` plus
`--jit-compiler target/debug/neoclr-codegen` and
`--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Both executable checks intentionally return exit42.
