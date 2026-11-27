# Imported nongeneric class bases — 2026-11-27

The preceding audit's two-assembly inheritance rejection is fixed for nongeneric
imported bases. The writer persists ordinary TypeDef.Extends -> TypeRef -> AssemblyRef
identity. No new stream flag, wrapper type or instruction is introduced. The C# reader
preserves that reference; it no longer mistakes an unrelated namespace's ValueType
name for the System.ValueType foundation.

The runtime resolves the exact dependency declaration, rejects value/interface/sealed
or generic base definitions, and counts provider-owned instance fields through bounded
ancestry before assigning local derived field offsets. Provider fields are not copied
into the derived TypeDef. Existing linking and verification still enforce constructor,
visibility, object-root and virtual-slot contracts. Missing dependencies reject.

## Validation

- `clr.log`: authored provider/consumer images round-trip exactly and execute on .NET.
  A provider-local ancestor adds an unused private field before Base's private value;
  Derived adds another private field, chains the imported constructor, overrides Read,
  calls its base implementation and returns 42 through virtual dispatch. Reflection
  verifies the base remains owned by the provider assembly. A separate metadata-only
  name control admits Example.ValueType as an ordinary reference base; that control
  does not claim dependency execution.
- `nominal-suite.log`: the full extended nominal metadata suite exercises this change
  alongside existing mappings. The new imported-class test checks execution and
  missing/sealed/interface/value dependency rejection. Consult the final summary for
  the exact count/result rather than inferring platform-wide qualification. All 230 pass.
- `native.log`: the same authored transitive-storage/override fixture executes natively
  on macOS ARM64.
- `ExternalBase.log`, `ExternalBaseConsumer.log`, `interpreter.log`, `jit.log` and
  `results.json`: direct Raven provider and consumer compile as ExtendedCli against
  full core. A private provider field, derived field, base constructor/base call and
  override dispatch through a Base-typed variable return 42 in both engines.
- `hashes.json` identifies the executable Raven artifacts and toolchain. `api.log`
  records API reference fingerprint validation.

The Raven source is in samples/metadata-forwarding/external-bases. No opcode
normalization, authored caller or compiler source changes are used. The source syntax
and behavior remain Raven's existing semantics. .NET constructor/storage/dispatch
controls are the ordinary CLI comparison; neoCLR terminal-failure behavior is unchanged.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-external-base target/cli-external-bases-20261127/recheck
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking imported_class_bases
python3 docs/validation/cli-external-bases-20261127/run.py
python3 scripts/build-api-docs.py --check
```

The runner and projects use the checkout's SDK/core/seed/JIT paths; adjust them on
another machine. Rebuild neoclr and neoclr-codegen before using the runner after a
runtime change. The checked-in fixture is the final authored transitive-layout image.

Constructed external ancestry and imported abstract-class method combinations remain
unqualified. The public Native API already supports broader inheritance; these are
remaining migration gaps, not new semantic exclusions. Full dependent-library builds,
format-default cleanup and integration handoff remain open.
