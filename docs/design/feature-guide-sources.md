# Technical sources for the feature guides

Use these records when a platform change affects an example, a support limit
or an observable result. Keep the complete evidence with the experiment or
specification. The corresponding guide should tell the reader what to do
and what they can observe.

## Execution and deployment

- **Garbage collection.** The [runtime contract](../runtime-gc.md) covers
  counter ownership and collector selection. In the isolated AOT HTTP
  experiment, a worker traces a heap snapshot. The owner captures and
  validates it, reclaims objects and can fall back to synchronous collection
  under pressure or when the snapshot is stale. See the [collector evaluation](concurrent-gc-evaluation.md)
  and [HTTP review](../experiments/concurrent-gc-http/REVIEW.md).
  The public collector choice remains `mark-sweep`.
- **Diagnostics.** The [attachment experiment](../experiments/runtime-diagnostics/README.md)
  describes the local socket and instrumented host. The [session contract](../diagnostic-session-format.md)
  defines the archive and snapshot age. The [native sampling procedure](../experiments/runtime-async/native-profiling.md)
  rebuilds the host with debug symbols. It is a different workflow from reading
  counters in a running application.
- **JIT and AOT.** The [inlining study](../validation/inlining-20261028/README.md)
  covers small integer and Boolean leaf methods. `NoInlining` opts out.
  `AggressiveInlining` permits larger candidates subject to safety checks.
  The [reachability study](native-reachability.md) records why the limit was
  raised to 4,096 for a macOS ARM64 HTTP input with 2,055 selected functions.
- **Size.** The [October 2026 measurements](../../benchmarks/native-size/macos-arm64-20261021.json)
  report a 94.96 KiB Unicode greeting executable and a 9.37 MiB JSON mapping
  executable with retained metadata. Use the [measurement procedure](../../benchmarks/native-size/README.md)
  before comparing other builds. These values apply to those inputs and host.
- **Tasks.** See the [suspension experiments](../experiments/runtime-async/README.md)
  for stack and scheduler behavior. The [native entry-point contract](../native-result-entrypoints.md)
  records how return values, failures and command exit codes are tested.

## Declarations and metadata

- **neoIL.** [The tour test](../../tests/neoil_tour.rs) assembles and verifies
  [the program](../../samples/neoil-tour/main.neoil), serializes the module
  through JSON, loads it and checks for `Int32(42)`. This exercises the JSON
  path only. See the [assembler reference](../neoil.md) for instruction
  encodings, aliases, legacy `Void` conventions and serialized metadata.
- **Modules.** The [module specification](../declaration-modules.md) covers
  ownership and persistence. In neoCLR an empty module has a catalog entry.
  Projecting a module onto a .NET namespace loses that separate identity.
- **Generics.** The [imported constraint library](../validation/imported-special-constraints/raven/Library.rvn)
  and [three-assembly receiver test](../experiments/self-struct/README.md)
  check constraints across assembly boundaries. The latter forwards
  `Reading(73)` and rejects a class implementation. See [variance](interface-variance.md)
  for conversion rules and [function-dependent methods](generic-function-methods.md)
  for signature substitution.

## Walkthroughs and archived exercises

Use the [file I/O application](../experiments/storage-poc/README.md) to
demonstrate exclusive creation, reader ownership and seeking. The older
[sensor report walkthrough](../../api-docs/file-transformer.md) targets a
September bridge snapshot and uses a private JSON tree. Keep its
[original project](../experiments/file-transformer/README.md) in the repository.

The website excerpts the [provider example](../experiments/storage-provider/Main.rvn),
[queued read](../experiments/pending-read/Main.rvn) and [key comparisons](../experiments/object-equality/Main.rvn).
Keep the provider and queued read projects in the repository. Both use
`Utf8`, now internal to System.Runtime. The provider also predates the
cancellation parameters on stream methods. Use their recorded outcomes
for the walkthroughs until the projects build with the current SDK.
The equality example still runs with the development SDK. Publish its
source and expected output together. Keep the older `App.neoil` project
and verifier here. The [runtime architecture
contract](../architecture.md) covers the host and runtime boundaries.

For callbacks, [Boolean callbacks](../experiments/boolean-callbacks/Main.rvn)
mutates fields through a captured reference. Reassigning a captured local in
the [earlier example](../experiments/raven-target/samples/application-delegates.rvn)
requires separate compiler support.
