# JIT execution

In a current macOS ARM64, GNU/Linux x64 or Windows x64 development bundle, `neoclr run app.dll` starts the JIT. Original-scope verification runs before application code, including checks on unused bodies. As execution reaches application methods, the JIT admits their exact closed identities and publishes native continuations. Framework methods run on the source host by default. Both tiers use traced managed frames.

For clean-install instructions, see [GNU/Linux x64](linux-x64-jit.md) and [Windows x64](windows-x64-jit.md).

## Build, run and publish

In the development SDK, use `neo build` or `neo run` in the directory containing `raven.toml`. When the manifest is absent, the SDK opens a single `.rvnproj` in that directory. To select a project and pass arguments, use `neo run --project Echo.rvnproj -- "two words" "" café`. Add `--interpreter` before the separator to select the interpreter. Application arguments follow the first `--` unchanged. The SDK invokes its bundled Raven compiler and propagates the exit status.

Development host builds accept `neoclr Echo.dll -- "two words"` for the default JIT and `neoclr --interpreter Echo.dll -- "two words"` for the interpreter. Both use the same dependency lookup and exit status as `neoclr run`. Preview 25 uses the explicit `run` spelling.

Build the managed executable with Raven and keep the path Raven prints.

```sh
neo build
neo bin/neoclr/Echo.dll -- "two words" "" café
neoclr --interpreter bin/neoclr/Echo.dll -- "two words" "" café
neo publish -r osx-arm64 bin/neoclr/Echo.dll
bin/neoclr/publish/osx-arm64/Echo "two words" "" café
```

Everything after the first `--` in a run command is passed to the application, including an empty argument, another `--`, or an option name such as `--interpreter`. The shell handles quoting. The published executable accepts arguments directly.

**Framework references.** For a compiled application in an installed SDK, both engines locate `lib/bundle.json` relative to the runtime executable. The catalog supplies `runtimeSeed` and `assemblyNames`; the load set includes `System.Runtime.dll` as its Object library. This is a shared installation contract. Raven's project build resolves references during compilation. In Preview 25 builds of native Raven executable projects, the compiler writes `App.deps.json` beside `App.dll` and stages the private libraries there. Copy the application output directory to another machine with a matching SDK and run `neoclr run App.dll` or `neoclr run --interpreter App.dll`. The runtime reads the version-1 manifest, resolves paths relative to the application, and checks each private DLL’s native assembly identity (name, version, culture, public-key token and flags). An invalid manifest, missing listed file, or mismatched identity fails before entry. For a native reference absent from the manifest, it looks for `Name.dll` beside the application and follows its references. Unrelated files are ignored. An explicit `--module path/to/Library.dll` remains available for manual load sets. Preview 24 requires that option for private dependencies. Both engines accept explicit load-set flags for development and diagnostic work.

**Native publishing.** The development SDK accepts both `neo publish` and `neoclr publish` with the same options. Use `neoclr publish` with the Preview 25 macOS kit. `-r` selects the native build host. Use Python 3 with Xcode command-line tools on macOS ARM64, a C compiler and GNU binutils on GNU/Linux x64, or an x64 MSVC developer shell and Windows SDK on Windows x64. See [Publish Echo on Linux and Windows](x64-console-aot.md) for development kit commands and release availability. Set `NEOCLR_NATIVE_BUILD_KIT` to the kit directory when it is installed separately. A CLI inside the kit discovers it automatically. For a source build, the variable can point to the source checkout when the CLI has a matching adjacent code generator and SDK libraries. Publishing starts from the compiled assembly, verifies the load set, emits a native object and links its runtime services. It never invokes the Raven compiler.

The executable goes in `publish/<RID>/` beside the input assembly. Use `-o <directory>` to select its destination, `--module` for private dependencies, and `--profile http` for the HTTP host. For Preview 25 Raven native projects, the publisher includes the same manifest and app-local private dependencies as the run command. The publisher accepts an adjacent `<assembly>.reflection.json` or explicit `--reflection-roots <file>` for closed-image reflection. A successful republish replaces the native executable atomically. Stage application assets and configuration alongside the published program as needed.

## Execution policies

| CLI selection | Execution policy |
| --- | --- |
| Default in a supported JIT bundle, or `--execution jit` | On-demand admission and mixed execution. `demand-jit` remains a compatibility spelling. |
| `--execution interpreter` | Standalone interpreter. Select explicitly on hosts awaiting JIT qualification, including Windows x64. |
| `--execution closed-jit` | Closed-image preparation with native method compilation on first use on macOS ARM64. On Windows x64 this selects the qualified compatibility backend. |

### Choosing a policy

For an interactive launch, use the default. On frozen Shipping inputs the JIT reached the first verified PostgreSQL quote in 6.43–6.64 seconds. The closed-image native reference took 255.64 seconds but served warm quotes in 22 ms. The interpreter also outperformed experimental scalar publication once publication stabilized. [Four-policy comparison](../benchmarks/execution/managed-startup/demand-integration/readiness/shipping.md)

The JIT retains loaded reflection metadata. The earlier `NEOCLR_JIT_LAZY` switch applies only to the closed-image backend. A caller that requires a reflection retention manifest should explicitly select `closed-jit`. The development JIT defaults to 100 million instructions per invocation. Use `neoclr run app.dll --instructions <positive-count>` to set the budget explicitly. All requests within one Main share this budget. Waiting consumes no instructions and completing a request does not replenish it. Exhaustion terminates the invocation with an instruction-limit fault. Use a published native executable for an indefinitely running service. The JIT uses the managed mark-sweep collector and a thread-local publication arena. Native imports and child-process host contracts need further qualification. These limits matter for long-running services. Native AOT remains the deployment target.

The development JIT bounds live managed arrays across the invocation, including concurrent requests. Its default element budget is 65,536. The byte budget allows storage for that many flat VM value slots, with a 16 MiB minimum. The macOS ARM64 build uses 528 bytes per slot, giving a 33 MiB default. Elements inside arrays can also own text and nested values. Use `neoclr run app.dll --array-elements <count> --array-bytes <bytes>` to set the ceilings independently. These are live payload limits. The host allocates storage as the program needs it.

Framework promotion and direct lowering remain independent experiments. Set `NEOCLR_WARM_PROMOTE` to a positive call threshold to publish eligible framework leaves. `NEOCLR_WARM_NONLEAF=1` includes ordinary closed non-leaf methods. `NEOCLR_DIRECT_SCALAR=1` lowers eligible scalar sequences in published methods. Leave these variables unset for default behavior. `NEOCLR_DEMAND_TRACE=1` records publication diagnostics.

### Eager JIT retirement

The last macOS eager implementation, runner and evidence are preserved at [archive/eager-jit-20261231](https://github.com/marinasundstrom/neoCLR/tree/archive/eager-jit-20261231). The macOS managed closed-image backend now always compiles on first use and rejects the former eager selector. Cranelift lowering, import binding, host lifetime, stack maps and AOT object emission retain their existing consumers. Windows x64 still needs the eager host adapter for explicit compatibility until its replacement passes the Windows CLI, HTTP and framework gates. Release packages retain their published policies.

### Closed-image JIT installation

The runtime discovers `neoclr-codegen` (`.exe` on Windows) and
`neoclr-jit-host.dylib` (`.dll` on Windows) beside its own executable. Standard
libraries come from `../lib/bundle.json`; extra `--module` dependencies are merged
with those libraries. Explicit `--jit-compiler`, `--jit-host`, `--system` and
`--object-root` overrides remain available. Helpers are trusted native code and
are never discovered relative to the guest or current directory. Missing tools
are errors, with no silent interpreter fallback.

Development JIT runs can supply an explicit metadata-retention policy:

```sh
neoclr run app.dll --execution closed-jit --reflection-roots roots.json -- --filter collection
```

`--reflection-roots` is a single file path relative to the calling directory (quote
paths containing spaces). The CLI requires an existing file and forwards it unchanged
to the selected backend, which validates its schema and source identities before
execution. No ambient policy is discovered. Missing, duplicate or malformed options
fail; an invalid policy does not fall back to interpretation. The option is rejected
with `--execution interpreter`, whose loaded metadata is not trimmed.
See [schema-5 module/function/attribute retention](experiments/guest-functions/native-retention/README.md).
[The CLI consumer](experiments/guest-functions/native-retention/cli-validation.json)
passes on macOS ARM64, including missing-retention faults. Windows retention execution
is not qualified by this check.

Prepare a development installation from a verified compiler/library bundle and a
passing native host recipe:

```sh
python3 scripts/prepare-jit-bundle.py \
  --bundle target/development-bundle \
  --runtime target/release/neoclr \
  --jit-compiler tools/aot-poc/target/release/neoclr-aot-poc \
  --host-recipe target/native-async-validation/validation.json \
  --output target/jit-install
```

On Windows use a passing native HTTP `build.json` recipe and `.exe` binaries.
The preparer rebuilds the helper, stages matching tools and records hashes. Use
`--libraries` with its matching `--compiler-directory` to replace an old compiler
and library pair coherently. Default development limits are a 32 MiB managed heap
and 4 MiB byte arrays, configurable at preparation with `--heap-bytes` and
`--byte-array-limit`. These are bounded experimental hosts, not general production
memory limits. Standalone interpreter packages do not contain JIT dependencies;
select `--execution interpreter` explicitly on supported JIT hosts.

On macOS ARM64, `--owned-heap` explicitly opts the development JIT helper into
same-thread exclusive arena ownership. This enables the existing allocator's
owned-heap fast paths. The host acquires an empty arena and releases it after all
scope/root cleanup, including admission and fault exits. Native helpers must obey
that arena contract: only the runtime may modify descriptors or arena cursors;
cross-thread arena operations and ownership transfer are unsupported. This is not
a shared-heap or general native-FFI qualification.

The default remains external-heap behavior. Preparation removes inherited ownership
defines from reused recipes unless `--owned-heap` is selected, and records
`jit.heapOwnership` as `exclusive-thread` or `external` in the manifest. The option
is currently rejected on Windows; its default behavior is unchanged. Ownership
and collection policy are independent. Supply `--gc-policy paced` to prepare a
host that schedules collections by allocation and boundary budgets, or
`--gc-policy stress` to collect at each eligible boundary during lifetime
testing. Omitting the option preserves the recipe's setting. The preparer
records an explicit choice in `jit.collectionPolicy`.
[Host qualification, tests and packaging limitations](../benchmarks/execution/owned-jit-host/README.md).

The runtime launches the optional compiler backend with inherited standard streams.
The backend selects the executing host, compiles the verified closed-world assembly
in memory and runs its entry. Guest output is streamed normally and its exit code is
returned, without the private probe's JSON footer. Arguments after `--` reach the
guest, including empty strings, Unicode and option-like text. JIT resources are
released before backend exit. Compilation/host errors remain explicit; there is no
silent fallback to interpretation. No guest AOT object is emitted by this run command.

`--execution interpreter` selects existing interpretation. Omitting the option selects JIT on the supported hosts. Debugging remains interpreted. Interpreter-only instruction
budgets, array budgets, GC diagnostics and `--show-result` are rejected with JIT rather
than ignored. Native execution retains the current host's bounded heap/operation
limits and has no instruction quota. AOT project builds remain separate.

## Historical closed-image qualification

The remaining sections describe the dated closed-image development and release gates. Use the policy table above for current launch commands.

### Additional library qualification

The macOS development CLI passes all 16 JSON DOM and 12 JSON stream tests in JIT
and AOT ([evidence](experiments/jit-cli/json-validation.json)), plus eight
encoding/stream tests in JIT ([evidence](experiments/jit-cli/encoding-validation.json)).
The JSON run exposed and fixed shared native selection of unselected generic
collection overloads after specialization. The first private shape reuses its
source name; selection must distinguish its closed methods from remaining open
templates. Original metadata verification remains required. This is an internal
lowering correction, with no Raven API or compiler bridge change.

## Target status

macOS ARM64 has executable [CLI HTTP evidence](experiments/jit-cli/http-validation.json)
and [JIT-only test-framework evidence](experiments/jit-cli/framework-validation.json). The Windows x64
implementation uses the Windows calling convention, the same inline stack probes as
AOT, a helper DLL with explicit native exports, and UTF-16 entry arguments. The shared
host preserves the UTF-8 byte-stream contract by disabling CRT translation during the
call and restoring the prior modes afterward. The
[Windows execution gate](experiments/jit-windows/README.md) passes at `f993e94b`:
22 HTTP and 23 framework cases, plus scalar JIT and CLI checks. Windows ARM64
remains a separate target gap.

Like .NET, code generation and runtime services are separate concerns; see the
[existing execution investigation](native-execution-investigation.md). Reusing the
AOT libraries and rooted operation scope avoids a second HTTP implementation. The
current optional compiler process keeps Cranelift out of interpreter-only builds,
at the cost of process startup and an explicit host/tool installation. In-process
integration and tiering remain future work. The post-Preview-18 opt-in lazy
backend below retains the optional compiler process.

## Test policy and the eventual default

The author directs JIT to become the default when judged ready, assessed by running
our tests routinely with JIT. Interpreter and AOT remain supported and tested
selectively when relevant to the behavior or target being changed. This is not a
requirement to run every test in every mode.

The runtime-library harness now accepts repeatable `--mode jit`, `--mode interpreter`
and `--mode native` selectors. JIT discovers the helper from prepared bundles, with an optional `--jit-host` override; the existing `--aot` option
selects the backend compiler for both native and JIT work. For example:

```sh
python3 scripts/test-runtime-library.py \
  --bundle target/extension-indexer-final-bundle \
  --aot tools/aot-poc/target/release/neoclr-aot-poc \
  --mode jit --jit-host target/jit-cli-http-validation/host.dylib \
  --suite index-range --suite runner-contract \
  --output target/jit-cli-framework-validation
```

Selectors, intentional failures, bounds guards and entry arguments all use the
selected modes. JIT-only and interpreter-only runs compile the Raven project directly to metadata,
without emitting a native object or linking an executable. Interpreter-only runs do
not require the native compiler ([focused interpreter check](experiments/jit-cli/interpreter-validation.json)). The omitted-mode default is now JIT, and its run commands omit `--execution` to exercise the CLI default.

Qualification covers representative library suites and HTTP/lifetime behavior,
installed helper discovery, and routine JIT test coverage. Keep explicit
mode selection and visible unsupported-program diagnostics after the switch.
Use focused interpreter/AOT parity checks for changes to shared lowering, GC, async
lifetime, platform bindings or other mode-sensitive behavior. AOT remains the preferred
deployment target. These criteria are implementation work, not a new approval step.


Runtime-managed suspension is enabled by the default CLI on macOS ARM64. Windows
x64 currently uses compiler-generated async state machines; native runtime
suspension and Windows ARM64 JIT remain gaps. Unsupported programs report compiler
errors. Eager closed-world compilation, the external compiler process, bounded
native heaps and interpreted debugging remain development limitations.

## Installed default qualification — 2026-10-12

The [completed default-mode gate](experiments/jit-cli/default/README.md) validates
29 macOS library suites from a relocated installation, eight HTTP cases on each
supported host, and the current Windows scalar/CLI/framework checks. Preparation
includes the complete text/time-zone helper. These results qualify the development
default; the remaining platform and execution limits above still apply.

### Shared runtime services in separately compiled libraries (2026-10-12)

The SQL provider and its consumer can each include the existing opt-in async adapter.
Original-scope verification already accepts their independently declared, exactly
matched private InternalCalls. Native lowering now also gives explicitly admitted
free service placeholders unique private names before re-verifying its flattened
module. This extends the existing seed-service renaming to services absent from the
bundled System seed; it neither merges source identities nor admits arbitrary host
calls. Reports preserve each original definition/name and its private compiled name.
The focused `sql_linking` native-tool test covers admitted and unadmitted variants;
[SQL qualification](experiments/sql-postgresql/README.md) supplies the real consumer.
The change is shared by JIT/AOT selection; it introduces no host ABI or compiler setting.

Explicit managed `GC.Collect` uses the shared native collector when `--native-gc`
is enabled, independently of runtime suspension. This applies to generated async
state machines on Windows x64 as well as macOS ARM64. The collector uses the
published guest and host roots; enabling it does not enable runtime async on Windows.

### Private cryptography host integration — 2026-10-12

Development bundle preparation now includes the standalone cryptography archive
and byte-array adapter alongside text, time-zone and network services. Default JIT
execution explicitly admits the four verified cryptography InternalCalls. Prepare
and use matching runtime, native compiler and host versions together; older helper
libraries cannot supply the new symbols. The bundle manifest records
`jit.cryptography: true`, and preparation hashes the provider sources and archive.

The [installed qualification](experiments/native-cryptography/README.md#installed-jit-host)
uses the normal CLI without host, compiler or execution-mode overrides. This is
private runtime plumbing beneath the bounded .NET-style managed facade described
in the [cryptography reference](../api-docs/cryptography.md). Source AOT projects also link the provider on
demand; allocating/streaming overloads and packaged build kits remain separate gates. Windows uses the same preparation path and explicit DLL
exports; execution of this new checkpoint is pending its CI job.

## Opt-in lazy method compilation (development, 2026-10-26)

Set `NEOCLR_JIT_LAZY=1` on a source-built managed JIT invocation to lower and compile
method bodies on first use through stable typed trampolines. Unset it or use `0`
for eager compilation; other text values are rejected. This is not included in
published Preview 18 packages and does not change the collector default.

Selection, metadata/flow verification, GC maps and static-data preparation remain
eager. The compiler worker retains lowering state; called bodies are lowered,
compiled and published once, then their IR is released. Unused method IR is never
materialized. Lazy concurrent GC retains runtime store checks where the eager
compiler uses whole-program IR proofs to remove them. The mutator waits with existing roots
published. Native code and host ownership last through invocation cleanup. This
supports the existing single-mutator, nonmoving-heap contract, not arbitrary
concurrent managed callers or a moving collector. First-use compilation failures
are reported after host cleanup. The typed trampoline retains an indirect call
and extra frame even after warming up.

The diagnostic `JIT_RESULT` retains initial `compileAndFinalizeSeconds`, with
first-call compilation included in `invocationSeconds`. `lazyJit` reports selected,
lowered, compiled and uncompiled method counts plus first-call compilation time; it is
null for eager execution. `compilationStateReleased` is false for lazy mode because
the worker retains lowering state; `parentCompilationStateReleased` separately
records release of the caller's source containers. Initial preparation time alone is not process startup:
measure process-to-readiness and first response separately.

See the [design, GC contract and matched measurements](validation/lazy-jit-20261026/README.md).
Windows execution and broader concurrent-caller support remain unqualified.

On the qualified Apple M1 cohort, five-round HttpServer readiness medians improve
21–37% with the private Cranelift `speed` benchmark override, while post-warmup throughput falls 12–38% and first responses take
1.24–3.21 seconds. Small standalone startup changes are mixed. This is a bounded
opt-in baseline, not a recommendation to replace eager JIT by default.

### Lazy placement and processing continuity (development follow-up)

On macOS ARM64, opt-in managed lazy JIT now uses a bounded 64 MiB code/data arena
with system-allocation fallback. Reservation failure or exhaustion does not free
already published entries; both owners survive through native cleanup. The shared
instruction-cache publication boundary still applies. Eager JIT and other hosts
retain system placement. This is a host-qualified policy, not a portable speedup claim.

The resolver reports total mutator compilation wait and longest individual wait.
It still blocks the managed execution thread on first use; a compiler worker alone
does not permit other managed fibers to run during that wait. Warm direct-call
binding is a test-only experiment because paired results were inconsistent.
No unused method is lowered or compiled by the placement policy.

[Profiling, GC tradeoffs and HTTP load cases](validation/lazy-jit-optimization-20261026/README.md)
separate readiness, cold requests, warm throughput, CPU, memory and scheduling.
[CoreCLR, HotSpot, V8 and ORC comparison](lazy-jit-runtime-research.md) describes
alternative initial tiers and the ownership requirements for background work.

The downstream-I/O qualification also repairs single-address socket-connect
replacement lowering: its checked result publication now has the required GC
frame and exact admitted provider signature. Address bytes are copied into native
operation storage and callbacks remain host-rooted through completion/cleanup.
This does not qualify DNS or multi-address native providers for concurrent GC.
