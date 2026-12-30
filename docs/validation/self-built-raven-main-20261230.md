# Native core qualification with self-built Raven on .NET 11

On December 30, 2026, the self-built compiler from Raven main compiled all
323 Raven sources in the neoCLR System.Runtime project. It then compiled the
[full-core consumer](../../samples/metadata-forwarding/full-core/Consumer.rvn)
against that core. The sample imports Math.Max and indexes an integer array.
With the compiled core as both module and object root, verification succeeded
and the program returned 42 on macOS ARM64 under both the interpreter and JIT.

## Revisions and artifacts

- Raven main was `b40f1b6f6809623feab8979e566b910549282bf8`. We reused the
  [integrated .NET 11 self-build](https://github.com/marinasundstrom/raven/blob/b40f1b6f6809623feab8979e566b910549282bf8/docs/compiler/architecture/raven-port-progress.md#integrated-qualification-on-main-2026-12-30)
  from `033f4ed77c33b0a917d7d3721497b83e4844ac9d`. The Raven implementation
  and driver source trees match between those revisions.
  The driver loaded Raven.CodeAnalysis.Raven.dll with SHA-256
  `f17f85714fd4058eed64c190fdf02d5fb6f8a39fa444569437c1ff103a64987b`.
- At neoCLR `7e6bdf37a810bf18db1e0aea08ad092af56b2ad5`, core compilation
  reported RAV0332 on three private static helpers in reflection extensions.
  The qualified revision `3c3c0252f4c7faac984f775a636685693b34e977`
  gives those helpers assembly visibility.
- The self-built compiler produced System.Runtime.dll with SHA-256
  `8c223ecbdc5e8862eb0668bb7b518b8e5647f5bd051896894ec2b23d411a955c`.
  The maintained C# compiler independently passed the same gate with core hash
  `c41fd16650ee8558a4a3e3e6f4076df14b20bfe897c7584ab732f254cbb5905d`.
  Both emitted the same consumer image, SHA-256
  `70f604e4e815afc1c802513effb739eb83ad49f3516b620e617dd79e4ecaeefa`.

The self-built driver was run again from the main checkout at
`0a487c26889113ea66852c8c9876174d30b6479f`. Verification passed and
both engines again returned 42. This run produced core SHA-256
`67c76451fdef0210098186ade5fc14c6bb91b6ba1d02d654ad583810f6fa419c`
and the same consumer hash. The two checkout runs establish execution
compatibility; the core hashes differed.

## Repeating the native check

1. Build the runtime and JIT compiler with
   `cargo build --locked --release -p neoclr -p neoclr-codegen --bins`.
   Use the Preview 22 macOS ARM64 JIT host.
2. Run `dotnet "$driver/rvnc.dll" neoclr --project "$core_project"` on
   runtime/System.Runtime/src/System.Runtime/System.Runtime.rvnproj.
   The qualification used isolated output directories with absolute paths for
   the two source globs and ownership.json. Use the project's default native
   image format.
3. Build the consumer with the same driver. Use an executable net10.0 project
   with assembly name FullCoreConsumer, explicit Consumer.rvn input, NeoCLR
   target platform and metadata format, RavenNeoClrNativeCoreReference set to
   the core from step 2 and RavenNeoClrRuntimeContracts set to the same ownership.json.
4. Create an empty System seed containing `.module System` and `.references ()`
   on consecutive lines. Run `neoclr verify` and `neoclr run` on the consumer
   with `--system "$seed" --module "$core" --object-root "$core"`. Use
   `--execution interpreter` for one run and `--execution jit --jit-compiler
   "$codegen" --jit-host "$host"` for the other. Verification exits 0 and
   each execution exits 42.

The separate Extended CLI full-core check stopped at emission with both
compilers because associated type declarations require native image output.
Hosting the compiler itself on neoCLR remains a separate milestone.

## Investigating the different core hashes

The two original images contained the same 641 types and 4,215 functions.
Comparing definitions by identity and signature, resolving token references
and matching synthesized type names accounted for the differences in the
native payload. Separate builds from a single checkout then exposed a missing
function in one image.

A controlled build placed the generic record before System.Object. The old
binder found neither Equals nor GetHashCode while registering the record,
returned before creating the copy constructor, and emitted 4,214 functions.
Placing Object first emitted 4,215. The differing order came from enumerating
the workspace's dictionary keyed by freshly generated document IDs.

[Raven's compiler fix](https://github.com/marinasundstrom/raven/commit/6605c76ea58feeaa59292040afbd24eb4c272868)
preserves project document order and registers the copy constructor before
checking equality members. The record-first case now emits the same internal
single-argument constructor as the object-first case.

Three fresh C# seed processes compiled the complete native core from
neoCLR `ed836a04a226c807eba8274c2bd93275a59d8f5d`. Each emitted an
11,801,150-byte image with 641 types, 4,215 functions, and exactly one
internal `KeyValuePair<K,V>` copy constructor. The raw images compared equal
and had SHA-256 `7efc22c138980601e81d1242e55c8d08db503e7dd9377ff0544290c4928bf1ab`.
The full-core consumer verified and returned 42 on both engines.

### Verification with the self-built Raven compiler

The previously self-built Raven compiler compiled Raven.CodeAnalysis.Raven
from Raven `6605c76ea`. The resulting compiler passed both focused regression
tests. Three fresh driver processes emitted the complete System.Runtime image.
A fourth process used a different checkout path. All four files compared equal
byte for byte and had SHA-256 `7efc22c138980601e81d1242e55c8d08db503e7dd9377ff0544290c4928bf1ab` (11,801,150 bytes).
Each of the three inspected images contained 641 types, 4,215 functions and
one internal `KeyValuePair<K,V>` copy constructor. The consumer verified and
returned 42 on the interpreter and JIT.

## Paired experiment retirement

| Experiment | neoCLR | Raven | Outcome |
| --- | --- | --- | --- |
| Associated quantity units | `637d88dca` | `e51160772` | Both main branches contain their respective tips. The experiment added a library contract and compiler support for native associated-type bindings. |
| Web endpoint errors | `edf229c48` | `b49144b8e` | Both tips are on main. Neo.Web exposes the typed errors. Raven supports chaining operations with different error types. The Raven remote had stopped at the earlier merged commit `ab2dc4caf`. |
| PostgreSQL SQL macro | `563c5235b` | No corresponding branch in the audited refs | The macro implementation, consumer and editor tests landed in neoCLR. |
| Imported billing operators | `718a88ba8` | `9323b0074` | Raven main generalized receiver handling in `7314eb7cd`. The original consumer produced 150 USD on each engine. Both repositories retain their original tips under `archive/money-rate-operators`. The [Neo.Units implementation and tests](../../extensions/Neo.Units/README.md) include coverage for competing imports. |
| Scalar parameter defaults | Detached edits based on `3ae0076c9` | Detached edits based on `555c0d7fb` | The runtime and metadata support landed in `e4f776132`. Raven landed the compiler capability and test in `551883cf8`. The original edited worktrees were archived locally before removal. |
| Integer refinements | `experiment/refinement-types` | `experiment/refinement-types` | Both branches still contain unique work. Raven emits range contracts and validators. neoCLR enforces them at reflection boundaries. |
