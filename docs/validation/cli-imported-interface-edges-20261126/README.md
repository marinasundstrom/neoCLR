# Imported interface relationships — 2026-11-26

The existing authoring contract permits imported interface bases and implementations.
Extended output now persists nongeneric contracts through ordinary CLI InterfaceImpl
rows pointing to TypeRefs. The snapshot reader retains these references; the runtime
load-set catalog checks that they resolve to interfaces. Local interface cycle checks,
duplicate/per-owner limits and ordinary linker conformance checks remain in force.
No synthetic nominal definition or new metadata extension is introduced.

Raven's typed imported-interface locals also expose the related reference-cast gate.
Nongeneric imported reference targets now use ordinary castclass/isinst TypeRef
operands. Catalog-resolved reference classification admits them during body lowering;
local relationship traversal admits upcasts through imported interface edges. This
preserves existing casts, null behavior and interface dispatch semantics. The mapping
follows the existing CLI interface/cast contracts recorded in the
[extended profile](../../design/extended-cli-v1.md); it does not redesign the type system.

## Coverage

The authored provider declares Reader.Read. The consumer implements it directly and
through a local Child interface. Four authored entry points and two Raven entry points
exercise direct/inherited dispatch and successful reference tests, returning 42.
BadCast fails with InvalidCast; NullCast and MissingTest reach NullReference at the
subsequent call, checking cast-null preservation and failed-isinst null behavior.
The shared loader test substitutes a provider defining Reader as a class and rejects
that InterfaceImpl target. The host test checks byte-exact snapshot round-tripping.

The sample is `samples/metadata-forwarding/imported-interface-edges/Consumer.rvn`.
The interface-only provider has no core reference; engine tests derive their selected
minimal core from the class fixture, which references System.Runtime 1.0. They load
the actual interface provider for positive execution. This avoids accidentally using
the unrelated fallback System.Private.CoreLib fixture.

Both engine checks pass. The 13-test interface regression group also passes,
covering local generic inheritance/variance, explicit implementation and Self.
Host authoring/snapshot and API documentation checks pass.

## Full-library checkpoint

The five unchanged foundation source libraries were rebuilt with the same isolated
projects and qualified production core as the previous checkpoint. Saved projects,
commands, exit statuses and logs are in `foundation/`.

| Library | Result |
| --- | --- |
| Neo.Options.Abstractions | Emission succeeds; execution not qualified |
| Neo.Configuration.Abstractions | Next gate: generic imported reference cast to Iterable<ConfigurationReloadRegistration> |
| Neo.DependencyInjection.Abstractions | Next gate: generic imported interface relationship |
| Neo.Logging.Abstractions | Next gate: generic imported interface relationship |
| Neo.Localization.Abstractions | Nested Optional.Some<T> import remains unsupported |

Generic imported relationships/casts and nested nominal imports remain migration work.
This bounded slice does not establish full-library execution, default-format readiness,
or completion of the port. Compiler Count/Dispose discrepancies retain their agreed
integration ownership. No Raven compiler source or Runtime Contract setting changes.

## Reproduction

Use the repository SDK environment and copy the matching metadata DLL/PDB to Raven's
driver directory before compiling. Fixture and tool hashes are in `artifacts.json`.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-interface-edges fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/InterfaceEdgeProvider.dll -o fresh/RavenInterfaceEdgeConsumer.dll samples/metadata-forwarding/imported-interface-edges/Consumer.rvn
cargo test --test cli_nominal_extended imported_interface_relationships
cargo test -p neoclr-codegen --test linking imported_interface_relationships
python3 scripts/build-api-docs.py --check
```

Copy fresh fixtures before engine tests. Rust validation uses CARGO_INCREMENTAL=0.
The website's linked host-API reference is updated; no website build is needed.
