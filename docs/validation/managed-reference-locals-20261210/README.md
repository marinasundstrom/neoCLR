# Managed-reference local integration — 2026-12-10

## Result and scope

Adapted archived neoCLR `ed3bcf4c2` onto main based on `b27bb95f8`.
The current extended CLI writer, reader and Rust decoder also needed explicit
BYREF-local admission; restoring only the old patch was insufficient.

Native intent and .NET semantics agree: the local aliases its original storage,
including a mutable struct indexer receiver, and mutation is visible through the
original value. CLI persistence uses the standard BYREF local signature (0x10).
Native ByRef metadata and runtime interpreter behavior already exist. No format
version/default, Runtime Contract option or compiler source change is introduced.
Owner/scope validation and reference-return, nested-reference, array-element and
generic-argument restrictions remain. The native backend must preserve this
contract as it grows; JIT local-reference support is still a gap.

## Compiler inputs and preservation

- Raven main `9b3dabcfb`, archived into an isolated source directory.
- Raven bootstrap `codex/raven-compiler-port` at `9d8411269`, copied with its
  existing optional-parameter working changes into an isolated source directory.
- Both C# compiler implementations and native adapters were freshly built against
  the updated neoCLR metadata project. These are compiler inputs from those
  branches, **not** a newly qualified Raven-language compiler build or self-hosting.
- The original bootstrap source manifest (5,021 tracked/untracked nonignored
  files) was byte-identical after these checks. Existing worktrees and the live
  bootstrap build were not changed. See `bootstrap-preservation.json`.
- Fresh isolated NeoClrMetadataProbe builds needed explicit direct references to
  the compiler and metadata projects in their temporary harness project. No Raven
  production project was edited. Build logs retain that successful setup.
- Runtime and codegen were rebuilt from this neoCLR tree. `hashes.json` records
  exact compiler, adapter, dependency, runtime, host and emitted-image hashes.

## Validation

The host metadata test `--managed-references` passes ordinary CLI CLR alias
mutation, observable BYREF local metadata, extended-image snapshot round-trip and
CLR execution, native projection and existing invalid-reference checks. Its
fixtures are in `tests/fixtures/cli-managed-reference-locals`.
The Rust focused regression executes both native and extended fixtures to 42;
malformed Void and nested-reference local signatures reject. The adjacent loader
suite passes all 276 tests; the subsequently added malformed-local test passes
separately (277 distinct passing cases). See `nominal-tests.log` and
`negative-local-test.log`.

| Compiler input and consumer | Native interpreter | Extended interpreter | Native JIT | Extended JIT |
| --- | --- | --- | --- | --- |
| Raven main: ordinary mutable struct indexer | 42 | 42 | 42 | 42 |
| Raven bootstrap: captured implicit Index receiver, Count evaluated once | 42 | 42 | rejected | rejected |

Rebuilt JIT reports `unsupported value type; references and generics require later
profiles` for the captured-reference case. Its value-profile local mapping does
not yet admit ByRef locals, unlike its parameter mapping. This is a retained
backend gap, not full native target qualification. AOT was not tested.
The main compatibility control confirms this bounded consumer, not a full rebuild
or execution of every production neoCLR library.

The full pre-existing bootstrap `--native-source-core` probe fails earlier on
`Unsupported node kind: RecordDeclaration` during portable lowering; the original
log is retained in `bootstrap-native.log`. The focused probe removes unrelated
record, generic and array workloads to exercise the exact integration contract.
Initial mixed Native-core/Extended-consumer fixtures exposed separate scope/type
mapping errors; the final matrix uses matching persistence for core and consumer.
The extended source core includes the required nullable marker constructors.
These exploratory failures were not patched in the compiler or bootstrap tree.

The guest API reference snapshot check passes. This host-only signature admission
is covered by `api-docs/experimental-metadata.md`; guest type selection is unchanged.
No website build or publication was needed.

## Reproduction

Build the selected Raven compiler and native adapter against this checkout's
`tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj`
in an isolated source copy. Build this directory's `Probe.csproj` with
`-p:RavenRoot=<isolated Raven root>` and `-p:WarningLevel=0`. Run the resulting
probe with `<output directory> Native|ExtendedCli captured|ordinary`.
Use `captured` for the bootstrap branch and `ordinary` for the main control.
`FocusedProbe.cs` owns a small explicit source core and writes its compiler inputs.

Run the generated Consumer.dll with LocalCore.dll as both `--module` and
`--object-root`, an empty System seed (`.module System` / `.references ()`), and
`--execution interpreter`. JIT needs matching `--jit-compiler` and `--jit-host`;
interpreter-only `--show-result` must not be passed to JIT. Exact commands and
exit codes are in `paired-interpreter-results.json` and `rebuilt-jit-results.json`.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --managed-references
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended managed_reference_locals
python3 scripts/build-api-docs.py --check
```

## Coordination and workspace cleanup

The author wants neoCLR main as the stable shared dependency and explicitly
requested coordination with **Bootstrapping Raven**. That chat confirmed it owns
only the active Raven-compiler-port worktree and its .NET optional-parameter work;
its frozen compiler build does not consume these neoCLR edits. It requested the
validated revision and restrictions and agreed not to overlap edits to main.

Removed the clean archived neoCLR integration worktrees after verifying all
ignored files were build outputs. Both archive tags remain. The dirty
`target/default-arguments/neoclr` and paired Raven worktree were preserved.
A separate neoCLR bootstrap branch/worktree from the integrated revision is a
proposed next step supported by the bootstrap chat; none was created in this slice.
Its current .NET task does not need that worktree. Future Raven work can continue
improving neoCLR without treating old parallel branches as the current dependency.
