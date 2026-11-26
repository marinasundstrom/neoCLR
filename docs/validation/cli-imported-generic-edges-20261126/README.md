# Constructed imported interface relationships — 2026-11-26

Extend the preceding nongeneric relationship slice to imported generic contracts.
InterfaceImpl targets use standard GENERICINST TypeSpecs with TypeRef definitions;
reference casts/tests use the same TypeSpec operands with castclass/isinst. Existing
signature construction provides complete arguments and local VAR scope. No new opcode,
metadata extension, compiler source change or semantic redesign is introduced. This
follows the existing CLI construction/interface mapping in the
[extended profile](../../design/extended-cli-v1.md).

The C# reader retains imported constructed edges without inventing local definitions.
The runtime reader admits their TypeRefs during declaration discovery and checks
resolved interface kind, arity, duplicate/owner bounds and generic scope when loading.
Owner scope validation now applies equally to local and imported interface signatures.
Self still requires an interface owner; generic method parameters are not valid in
these declaration relationships. Ordinary dependency/linker checks remain in force.

## Coverage

The existing interface-edge fixture adds Echoer<T>, a local GenericChild<T> inheriting
Echoer<T>, and concrete implementations of Echoer<Int32> directly and through
GenericChild<Int32>. The authoring check asserts TypeRef-based GENERICINST bytes for
both Int32 and VAR 0 arguments and byte-exact snapshot round-tripping.

Four new authored entry points test generic casts and isinst followed by dispatch;
two new Raven entry points use explicitly typed imported-interface locals and dispatch.
Together with the previous cases, the fixture executes twelve positive entry points
returning 42 and six cast/null fault entries. Bad casts fail with InvalidCast; casting
null and a failed isinst yield null and fault at subsequent invocation. The dependency
kind rejection remains covered by substituting a provider whose contract is a class.

The Raven source is `samples/metadata-forwarding/imported-interface-edges/Consumer.rvn`.
Existing fixture filenames are retained; artifacts.json identifies this revision.
The prior receipt remains historical evidence for the nongeneric revision.

All thirteen interpreter interface tests pass, including the expanded fixture; the
native fixture passes all twelve positive and six fault entries. Host raw-signature
and snapshot assertions, Raven compilation and the API snapshot check also pass.

## Full-library retry

Unchanged source projects, Runtime Contract configuration and qualified production
core match the preceding checkpoint. Saved projects, logs and exit statuses are in
`foundation/`. These are emission results, not execution qualification:

| Library | Result |
| --- | --- |
| Neo.Configuration.Abstractions | Advances to nested Optional.Some<() -> Void> import |
| Neo.DependencyInjection.Abstractions | Advances to RuntimeTypeHandle attached-primitive declaration gate |
| Neo.Logging.Abstractions | Advances to unsupported call.virtual.generic instruction persistence |
| Neo.Options.Abstractions | Still emits successfully |
| Neo.Localization.Abstractions | Still reaches nested Optional.Some<T> import |

These are remaining migration tasks. Full-library execution, default-format readiness
and final handoff remain open. Compiler Count/Dispose discrepancies retain their agreed
integration ownership. Broader variance/constraint combinations across imported
hierarchies are not exhaustively qualified by this bounded sample.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in Raven's driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-interface-edges fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/InterfaceEdgeProvider.dll -o fresh/RavenInterfaceEdgeConsumer.dll samples/metadata-forwarding/imported-interface-edges/Consumer.rvn
cargo test --test cli_nominal_extended interface
cargo test -p neoclr-codegen --test linking imported_interface_relationships
python3 scripts/build-api-docs.py --check
```

Copy fresh fixtures before engine tests; CARGO_INCREMENTAL=0 avoids new incremental
caches. The host API reference is updated. No unrelated website build is required.
