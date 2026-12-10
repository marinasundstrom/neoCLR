# Stable Raven main compatibility — 2026-12-10

## Result

neoCLR main `c4479ae7785876bcc8bb8dc6e51ce2b712c8dc8b` builds and runs
with the compiler built from Raven main
`544e0ed8a0f142596aad375d36778e46787817e0`, independently of the bootstrap
branch. This is a production System.Runtime build plus focused executable
consumers, not qualification of every library, platform or experimental feature.

## Independent inputs

Both source trees were exported with `git archive` of their exact main revisions
into `/tmp/neoclr-stable-main-20261210/{neoclr,raven}`. No bootstrap-branch
files, working edits, compiler binaries, runtime libraries or build output paths
were used. These are local main revisions; Raven main contains the integrated
metadata/compiler work. `inputs.json` and `hashes.json` identify the revisions and
all compiler/dependency/runtime/core/consumer artifacts.

Built the C# rvnc driver directly from Raven main for net10.0, with its native
adapter referencing the archived neoCLR main metadata project. The documented
`UseRavenCoreReference=false` driver bootstrap switch avoids requiring a
pre-existing Raven-built Raven.Core; it does not select the compiler-port branch.
The build ran source generators and succeeded with zero warnings/errors.
Command (all paths under the isolated exports):

```sh
dotnet build raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 -nr:false \
  -p:UseRavenCoreReference=false -p:WarningLevel=0 \
  -p:NeoClrMetadataProject=<export>/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj
```

neoCLR main runtime/codegen build also passed:
`CARGO_INCREMENTAL=0 cargo build --locked -p neoclr -p neoclr-codegen --bins`.
The existing native JIT host library is independently hashed; it is a neoCLR
runtime artifact, not a Raven bootstrap compiler input.

## Production core and execution

Compiled the complete checked-in System.Runtime source set with this fresh
compiler in Native and ExtendedCli formats. The isolated project copies only
set explicit output format and absolute paths to the exported source/ownership
files; no source subset, source edits or prebuilt core was substituted.
Both builds succeed with existing source warnings/informational diagnostics.
Each consumer uses its matching freshly generated System.Runtime.dll as its
compiler reference, execution module and explicit Object root, plus an empty
System seed.

| Consumer | Native interpreter | Native JIT | Extended interpreter | Extended JIT |
| --- | --- | --- | --- | --- |
| Array writes and iteration/sum | 42 | 42 | 42 | 42 |
| Generic ArrayList<int>: construct, Add, Count, indexed reads | 42 | 42 | 42 | 42 |

All four consumer compilations succeed. The collection JIT run reports the
existing DAM2004 advisory about reflection retention in dynamic-dispatch bodies;
execution still succeeds. The ordinary .NET array control compiles and returns
42 as well. An explicit `int[]` target selects mutable array storage on .NET;
initial ad hoc inputs using newer `int[](3)` allocation syntax or an untargeted
collection expression were rejected by this stable compiler. Those diagnostic
logs are retained, and no compiler change was made to accommodate the probes.

`core-results.json`, both `*-consumer-results.json`, `dotnet-result.json` and
logs retain exact commands, exit codes and durations. `verify.py` and
`consumers.py` record the executed orchestration. Their paths identify these
isolated exports; regenerate or update them for another checkout location.
Native project compilation removes inherited Raven/neoCLR-prefixed environment
settings to prevent accidental bootstrap configuration.

## Boundaries

No implementation fix was needed for these checks. This evidence supports the
stable Raven-main dependency policy and strengthens the earlier small-fixture
control with a fresh production core. It does not erase the separately recorded
JIT reference-local or broader bootstrap record-emission gaps, establish native
self-hosting, or claim full extension-library/platform qualification.
GitHub Actions stayed disabled before and after validation; the API reported zero
workflow runs for the tested neoCLR commit. All builds ran locally. Active
bootstrap work and its dedicated neoCLR worktree were untouched.
