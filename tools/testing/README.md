# neoCLR testing project (development)

Use Neo.Testing to verify observable behavior in Raven projects on neoCLR. It provides assertions, test discovery and serial execution.
It can be referenced as a Neo Framework project or source-included. It has no
benchmark project dependency. Its API direction follows TUnit; features are added
when required, without promising full TUnit compatibility.

In a development terminal, `neo test` announces preparation, starts the worker and prints `RUN` with the active test name before its setup begins. Each completed case prints its outcome immediately, including when output is redirected. The summary and JUnit report cover the complete suite. In a supported terminal, `neo test` shows PASS in green, FAIL in red and SKIP in yellow. Set `NO_COLOR=1` for plain text. Test IDs from `--list`, redirected logs and JUnit files remain plain.

## Components and APIs

| Component | Owner and contract |
| --- | --- |
| Raven library | [`tools/testing/Neo.Testing`](../../tools/testing/Neo.Testing): assertions, result reports, suite and runner |
| Compiler source generator | [Neo.Testing.SourceGenerator](Neo.Testing.SourceGenerator) discovers attributed module functions and emits their typed registrations in the same build |
| Metadata discovery | [`NeoCLR.TestDiscovery`](NeoCLR.TestDiscovery): native metadata inspection and typed registration generation |
| Repository harness | [`scripts/test-runtime-library.py`](../../scripts/test-runtime-library.py): build and validate named suites in selected modes |
| API reference | [Testing APIs](../../api-docs/testing.md), published on the site at `/docs/testing.html` |
| Examples and evidence | [Runtime tests](../../runtime/legacy/raven/tests/README.md), including data and category contracts |

Use `[Test]` with a descriptive backtick identifier when stating behavior, for
example ``func `ArrayList copy has independent storage`()``. Traditional names remain
valid when clear. Whenever prose is needed, put it in the identifier rather than
in the Test attribute; only description-feature contract fixtures retain those
arguments. Helpers and data sources keep conventional meaningful names. See the
[naming convention](../../docs/raven-conventions.md#descriptive-test-and-benchmark-names-2026-10-26).

`[Test]` marks a module function returning `Result<unit, TestFailure>`. Optional
`[Arguments(...)]` or `[MethodDataSource("Inputs")]` expands it into individual
cases. `[Category("fast")]` tags every row. The reference lists supported argument
constructors, provider shapes, identity rules and errors. Manual `TestSuite.Add`
and `Skip` remain available. Assertions return Results; return/propagate failures.

The framework is independent of compiler-provided reflection invocation: metadata
inspection generates typed Raven calls, keeping AOT reachability explicit. Runtime
sources run at registration; metadata inspection never executes tests or providers.

## Running repository tests

Use a matching native development bundle, runtime, JIT helper and AOT tool. Paths
below are inputs, not automatically downloaded dependencies:

```sh
python3 scripts/test-runtime-library.py \
  --bundle target/data-cases-bundle \
  --output target/my-test-run \
  --suite discovery-contract \
  --mode jit \
  --jit-host target/benchmark-data-v2/host.dylib \
  --runtime target/release/neoclr \
  --aot tools/aot-poc/target/release/neoclr-aot-poc
```

`--suite` and `--mode` are repeatable; modes are `jit`, `interpreter`, `native`.
The current harness defaults to native plus interpreter; pass modes explicitly.
`--execution-repetitions` repeats processes for evaluation. Use `--help` for the
maintained suite list. The harness checks expected output/exit codes, verifies final
metadata registration, checks unchanged inputs and saves `report.json` plus logs.
Intentional failure fixtures are successful harness checks only when they match.
Use a fresh output directory. Native builds need the platform's supported C toolchain.

## Compiler source generation

Build the host plugin once against the compiler used by your SDK. Run from the repository root with `NeoClrBundleRoot` set to the bundle directory.

```sh
dotnet build tools/testing/Neo.Testing.SourceGenerator
dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr --project runtime/System.Data/test/XmlSerializerTests/XmlSerializerTests.rvnproj
```

Reference the Neo.Testing library or include its sources, import `tools/testing/Neo.Testing.SourceGenerator/Registration.props` using a project-relative path, and call `RegisterDiscoveredTests(suite)` in Main. Each new `[Test]` function gets a deterministic ID automatically. An optional `[Test(Id: "xml.xpath")]` preserves a pre-existing selector. The generator supports backtick identifiers, descriptions, categories, inline arguments and array providers. Raven type-checks the generated callbacks. Set `NeoTestingGeneratorPath` to use a plugin DLL at another location.

## Two-pass metadata discovery

For an explicit registry and JSON inventory, use the same project with the metadata tool. Generate
that file with:

```sh
python3 scripts/discover-runtime-tests.py \
  --project path/to/Tests.rvnproj --bundle path/to/bundle \
  --output target/my-discovery
```

Set `NeoClrTestRegistry` to the resulting absolute `TestRegistry.rvn` path for the
final build with the same bundle. This helper is a discovery/build step, not a test
executor. The repository harness performs both compilation passes and verification.
A project's `Main(arguments: string[]) -> int` creates a suite, calls
`RegisterDiscoveredTests(suite)`, then returns `TestRunner.Run(suite, arguments)`.

## Guest runner selection and results

A built test executable accepts no arguments to run every case. Select by
`--filter <substring>` or `--id <exact-id>`, optionally combined with an exact
`--category <name>` and `--trait <key=value>`. All supplied conditions must match.
Add `--list` to inspect the selection or `--junit <path>` to export the results.
Runtime CLI launches use `--` before guest arguments;
standalone native executables receive them directly.

The console reporter prints PASS/FAIL/SKIP and totals. Exit codes are 0 for success,
1 for assertion failures, and 2 for invalid registration/selection. A runtime fault
is terminal; it is not converted to an assertion failure. Cases run serially and
continue after Result-based assertion failures. Runtime data-source faults are also
terminal. Reports carry individual case IDs, names and outcomes.

## Scope and next work

The current contract supports module functions, synchronous result-based tests,
inline scalars and typed array sources. Async tests, class fixtures, lifecycle hooks
and parallel execution remain gaps. See the
[parallelism proposal](../../runtime/legacy/raven/tests/README.md#parallel-execution-and-class-grouping--proposal-2026-10-11).
Categories select cases and never imply scheduling constraints. Migrate existing
program-style tests incrementally when that work benefits from the framework.
