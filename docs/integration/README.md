# Raven compiler and neoCLR integration

Use Raven `main` for compiler changes. It contains the C# seed and the self-built Raven compiler. To build an application with the released SDK, start with the [Raven and SDK guides](../guides/README.md).

Raven emits a managed assembly containing neoIL and neoCLR metadata. Older SDKs label this path `Native build output:`. In the timing data below, **native emission** measures machine-code generation and finalization in the JIT. Native publishing produces a target-specific executable ahead of time.

## Change a compiler contract

| Task | Start here |
| --- | --- |
| Bind or lower a language feature for neoCLR | [Raven Runtime Contracts](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/runtime-contracts.md) describes how the compiler selects library contracts for a target. |
| Change emitted metadata or its interpretation | Read [Raven’s neoCLR emission guide](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/neoclr-extended-cli.md) alongside the [neoCLR metadata format](../metadata-format.md). |
| Work on a temporary CLI encoding | Consult the [compiler-side bridge contract](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/neoclr-cli-bridge.md) and the [neoCLR integration notes](../raven-cli-bridge.md) for what the encoding preserves and where it is interpreted. |

## Qualify a project build

The development SDK includes the project driver introduced in Raven [`41b4d9216`](https://github.com/marinasundstrom/raven/commit/41b4d92166ed22fc375061d9d999e43d6a05544c). Its project driver checks each project's evaluated inputs and outputs in dependency order. A valid record under `obj/neo/build/` lets both `neo build` and `neo run` use the existing managed assembly. Launch still uses the selected execution engine. Runtime Contracts, assembly encoding and the runtime host are unchanged. Test a candidate compiler inside a disposable SDK with Raven’s `scripts/test-neoclr-project-freshness.py`. The check exercises source membership changes, local project references, private dependency staging and a compile failure before launch.

### Shipping and test-worker timings

Two local macOS ARM64 Shipping launches used the same compiler, 24 framework assemblies, project inputs and PostgreSQL database. The second launch preserved the managed DLL and receipt byte for byte, including their modification times and inodes. Both returned the English home page and the SEK 120.00 quote. These fresh-process wall times on a shared machine illustrate the scope of build reuse.

| From invoking `neo run` | First build | Existing build |
| --- | ---: | ---: |
| Compiler reports the assembly | 7.63 s | 4.10 s |
| Listener accepts connections | 16.23 s | 12.35 s |
| First correct home page | 16.58 s | 12.69 s |
| First correct database quote | 17.09 s | 13.23 s |

A second `neo test` still generated a fresh suite entry. The starter CLI also created a fresh app project. Raven conservatively rebuilds suites that use discovery generators. The Shipping test worker was rewritten on the second build. Two direct launches of that same precompiled DLL preserved its modification time.

| Test workload | First and second `neo test` | Two direct worker launches | Native emission in a separate traced launch |
| --- | --- | --- | --- |
| Generated Greeting, one test | 16.08 s / 15.92 s | 5.51 s / 5.83 s | 14 bodies in TestWorker.dll, 2.95 ms |
| Shipping, five tests | 45.68 s / 57.05 s | 39.43 s / 38.75 s | 173 bodies in ShippingQuoteTests.dll, 86.56 ms |

The default JIT kept framework methods in the source tier. With `NEOCLR_DEMAND_TRACE=1 NEOCLR_QUALIFY=1`, each `ENTRY_PUBLISHED` had a corresponding `NATIVE_EMISSION_NS` and there were zero framework publications. The emission timer covers native definition and finalization. Caller verification and continuation IR construction are outside this timer. Shipping reached its first publication at 5.03 s in the traced launch. An independent two-second startup sample found 313 of 320 main-thread samples inside linked-input validation during program loading.

For a repeatable comparison, run `neo test` twice, then run `neoclr run test/bin/neoclr/ShippingQuoteTests.dll --execution jit --instructions 2000000000 --` from the Shipping folder. Keep the untraced timings separate from diagnostic runs. The two next investigations are safe reuse of generated suite projects and the cost of validating framework inputs before entry.

A follow-up isolated the longest Shipping case, `shipping.forms`. It submits 23 requests through the in-process server with a fake rate service. Fresh, serial launches of the same prebuilt DLL gave **17.763 s suite, 22.77 s process elapsed and 22.36 s process CPU** with the JIT and **17.111 s suite, 24.33 s process elapsed and 24.05 s process CPU** with the interpreter. Each engine passed. These single observations provide a comparison of the cost shared by both engines.

In a separate eight-second sample during JIT execution of that case, 1,288 of 1,326 main-thread samples were in the VM execution path. The most frequent leaf symbols included hashing (174 samples), memory copying (125), freeing (99) and small allocations (82). Sampled callers included interface implementation selection, method resolution, generic type checks and live-array accounting. Further measurement should isolate repeated runtime lookups on this same case while preserving its 23 requests and exact results.

A discovery-only control used the same prebuilt Shipping worker for four fresh local launches, in JIT, interpreter, interpreter, JIT order. Append `-- --list` to the direct worker invocation. All four printed the same five IDs and names. The JIT took 4.75 s and 4.50 s wall time and the interpreter took 7.09 s and 6.83 s. This includes host launch, load checks, managed entry, registration and listing. No test bodies ran. The worker SHA-256 was `55d8a6c9925343f5c6e2e00218ea99ad200d3ec88af81b924f3ad8a605d5bd60`.

The [Shipping test execution profile](../../benchmarks/execution/shipping-tests/README.md) measures the response buffering, runtime loading, managed execution and garbage collection costs of this case on both engines.

### What makes the Shipping test worker rebuild?

On macOS ARM64, Raven `41b4d9216` built `test/ShippingQuoteTests.rvnproj` directly in serial compiler processes. The table measures wall time from starting the compiler to its exit. JIT worker startup and test execution were timed separately above.

| Discovery input | Suite entry | Build elapsed | Observed DLL behavior |
| --- | --- | --- | --- |
| Live generator | Same authored file twice | 8.12 s, 7.98 s | Rewritten both times, identical SHA-256 |
| Committed registry | Same authored file | 8.21 s initial, 4.03 s and 4.15 s on repeat | Both repeats preserved SHA-256 and modification time |
| Committed registry | Identical file contents at two successive new paths | 8.05 s, 7.61 s | Rewritten each time |

To reproduce in a disposable Shipping checkout, point `NeoClrBundleRoot` to the installed SDK and run `dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr --project test/ShippingQuoteTests.rvnproj`. For the registry control, set `NeoClrTestRegistry` to the absolute path of `test/runner/TomlRegistry.rvn`. For the entry-path control, set `NeoSuiteEntryPoint` to a new copy of `test/runner/Main.rvn` before each build. Compare worker inventories with `neoclr run test/bin/neoclr/ShippingQuoteTests.dll --execution jit -- --list`.

Both registries initially listed the same five tests. After adding a sixth attributed test, the committed registry still listed five even though the DLL rebuilt. Live discovery listed all six. This exposes two independent requirements for safe automatic reuse: a stable generated entry path and evidence that the generator would produce the same registrations and diagnostics. A fixed registry alone can silently omit tests. The roughly four seconds remaining on a receipt hit include starting the compiler and checking inputs.

The CLI now gives the generated entry a stable, content-based path when it discovers an authored suite project. In a local Shipping check, `neo test --list` with the explicit registry took 13.62 s on the initial build and 8.81 s on repeat, including JIT startup and listing. The repeat preserved the worker DLL modification time. With normal live discovery the CLI listed all five tests, then six after a test was added. `neo benchmark --list` also discovered `ParseCountryMenu`. Generator-free build reuse and live discovery remain distinct cases.

### Reuse after live test discovery

With Raven `97819759e`, the development Neo CLI keeps generated test projects and entries stable in `obj/neo/`. The neoCLR-enabled Raven driver owns source evaluation, dependency builds, checks for unchanged inputs and output validation. It can build an executable project's code as a separate library for tests. An SDK can certify its compilation-only test discovery generator by digest. Other generators continue to execute during build checks. See [Raven project build contracts](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/project-system.md#checking-a-test-build-before-opening-the-workspace) and [the CLI layout](../design/neo-cli.md).

With Raven `2693259c8` and the stable suite entry, Shipping can reuse its test DLL with its normal discovery generator. The driver runs discovery each time, so a generator can observe external inputs. It compares the ordered compilation trees, generator binaries, project inputs and existing outputs before skipping emission. Generator diagnostics take the full reporting path.

Three local macOS ARM64 `neo test --list` launches took **15.04 s, 10.62 s and 9.76 s**. All three printed the same five IDs. The second and third preserved the DLL modification time. These wall times include JIT startup and listing. The short series was measured on a shared machine. A separate Shipping fixture added a sixth test, rejected a duplicate ID with `NEOTEST001`, then returned to the original five after removal. Raven’s `scripts/test-neoclr-generator-freshness.py` also changes an environment variable read by a generator while leaving the project files untouched. It checks both a changed executable result and an error with otherwise identical generated code.

With the local development SDK selected, two complete JIT runs passed all five tests. The initial run took 44.38 s elapsed, with 30.03 s inside the test runner. The repeat preserved the worker, took 40.94 s elapsed and spent 30.51 s inside the runner. The remaining 10.43 s includes project evaluation, live discovery, receipt checks, process startup and work outside the runner timer.

## Qualify the SDK editor

Run `bash scripts/check-shipping-editor.sh /path/to/sdk` with VS Code on PATH after extracting a candidate SDK. The check installs the packaged Raven extension into a fresh profile, checks Shipping’s mixed project layout and creates a TOML-only app using the installed `neo init --tests`.

The January 2 candidate with Raven `7bdbf42aa` and CLI 0.3.0 passed on macOS ARM64, Linux x64 and Windows x64. Before the first build, VS Code showed the signature of `Console.WriteLine` and navigated from `Greeting.Message()` in `src/Main.rvn` to its declaration in `src/Greeting.rvn` on line 2. `neo build` produced `bin/neoclr/Starter.dll`, `neo run` printed `Hello, Neo!` on the default JIT, and `neo test` reported one pass. Compare source targets by canonical file path because Windows can return the long spelling of the workspace path. [Linux qualification](https://github.com/marinasundstrom/neoCLR/actions/runs/53314668631/job/165113711759) · [Windows qualification](https://github.com/marinasundstrom/neoCLR/actions/runs/53316907146/job/165116453426)

**Open editor gap.** On macOS, hover on `Greeting.Message()` inside the generated `test/GreetingTests.rvn` returned no result before a build. The application manifest includes `src/*.rvn`. The CLI constructs the suite project when running tests. Editor project discovery still needs to supply that suite context for unbuilt conventional test sources. Shipping’s authored suite projects already supply their source and framework references.

## Verify the change across repositories

Follow [Raven’s compiler rebuild guide](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/api/compiler-rebuild.md) to check compiler parity. For a native metadata change, the [self-built Raven qualification](../validation/self-built-raven-main-20261230.md#repeating-the-native-check) shows how to compile the core and a consumer, then verify the result on the interpreter and JIT. The [Preview 26 clean-install results](../preview-26-release-notes.md#clean-install-results) record what shipped.

Record compiler-facing behavior and limitations in both repositories using the [integration workflow](../../AGENTS.md). Earlier importer instructions, bootstrap branches and porting evidence are listed in the [history index](../history/README.md#earlier-raven-integration).
