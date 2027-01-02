# neoCLR benchmarking project (development)

Use Neo.Benchmarking to measure Raven workloads on neoCLR. Its design follows BenchmarkDotNet’s attributed benchmarks, parameter rows, isolated workers and warmup. The benchmark suite owns registration and correctness checks. The host runner selects engines and records timing samples.

## Components and APIs

| Component | Owner and contract |
| --- | --- |
| Raven worker | [`benchmarks/framework`](../../benchmarks/framework): BenchmarkSuite, callback protocol and attributes |
| Compiler source generator | [Neo.Benchmarking.SourceGenerator](Neo.Benchmarking.SourceGenerator) emits typed registrations during project compilation |
| Metadata discovery | [`NeoCLR.BenchmarkDiscovery`](NeoCLR.BenchmarkDiscovery): metadata-only typed registrations |
| Host runner | [`runner.py`](../../benchmarks/framework/runner.py): isolated processes, configuration, validation and JSON reports |
| Preparation | [`benchmarks/json/prepare.py`](../../benchmarks/json/prepare.py): current macOS build-recipe adapter |
| API reference | [Benchmark APIs](../../api-docs/benchmarking.md), site route `/docs/benchmarking.html` |
| Workloads | [JSON](../../benchmarks/json/README.md), [HTTP](../../benchmarks/jit-http/README.md), [scheduler](../../benchmarks/scheduler/README.md) |

`[Benchmark]` marks a module function returning `1` after checking correctness.
Independent benchmark-owned `[Arguments]`/`[ArgumentsSource]` create separately
selectable rows. Manual `BenchmarkSuite.Add` supports captured setup data. The
[reference](../../api-docs/benchmarking.md) documents signatures and current limits.

## What you can measure

A synchronous benchmark performs one operation, checks the result and returns `1`. The [execution worker](../../benchmarks/execution/Worker.rvn) sums integers, serializes a prepared JSON tree, and deserializes a document. Parameter rows let you ask how cost changes with input size. Run two implementations as separate cases, or run the same case on different engines.

| Measurement | Question it answers |
| --- | --- |
| Startup | How long does a fresh worker take to reach READY, including registration and setup? |
| First invocation | How long does one checked operation take immediately after setup, with zero warmups? |
| Batch latency | How long does a fixed number of checked operations take after warmup? |
| Steady state | What is the median guest-clock time per operation after warmup and batch calibration? |
| Batch throughput | How many checked operations per second does that batch sustain? |

The host records raw samples, reports median and range, and can display ratios
to a selected baseline engine. For steady state it calibrates batch size and
records an empty-loop control. For external batch measurements it uses the
requested counts. Use categories and key/value traits to select rows before
timing. Allocation diagnostics, GC counters and async benchmark callbacks
remain open.


## Compile a benchmark suite

With `NeoClrBundleRoot` set to the SDK bundle directory, build the compiler plugin once. From the repository root, build and list the [discovery worker](../../benchmarks/framework/Discovery.rvnproj):

```sh
dotnet build tools/benchmarking/Neo.Benchmarking.SourceGenerator
dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr \
  --project benchmarks/framework/Discovery.rvnproj \
  --run "$NeoClrBundleRoot/bin/neoclr" --execution interpreter -- --list
```

In your Raven project, reference Neo.Benchmarking or include its sources. Import `tools/benchmarking/Neo.Benchmarking.SourceGenerator/Registration.props` using a project-relative path. Mark each benchmark with `[Benchmark]` and register the entire suite once:

```raven
module Benchmarks.Example
import System.*
import Neo.Benchmarking.*

[Benchmark]
[Arguments(100)]
[Arguments(1000)]
func `Sum consecutive integers`(count: int) -> int {
    var total = 0
    for value in 0..count {
        total += value
    }
    if total != count * (count - 1) / 2 {
        Panic("Unexpected sum")
    }
    return 1
}

func Main(arguments: string[]) {
    let suite = BenchmarkSuite()
    RegisterDiscoveredBenchmarks(suite)
    suite.Run(arguments)
}
```

Use `NeoBenchmarkingGeneratorPath` for a plugin built at a different location. To compile an existing metadata-generated registry instead, set `NeoClrBenchmarkRegistry` to its absolute Raven source path. Both workflows use the same selectors and accept additional manual registrations.

## Prepare and run

The [execution benchmark](../../benchmarks/execution/README.md) prepares interpreter and JIT workers with a release bundle. Add `--mode aot` to an explicit engine selection for a native build on the current host.

The JSON preparation adapter requires a passing macOS HTTP recipe and matching
Raven compiler; it does not bootstrap the toolchain or qualify Windows automatically.
The following uses the same project-local inputs as the recorded validation:

```sh
python3 benchmarks/json/prepare.py \
  --recipe target/jit-cli-http-final/validation.json \
  --compiler /path/to/Raven.Compiler/bin/Debug/net10.0/rvnc.dll \
  --output target/my-benchmark-build \
  --source benchmarks/framework/Discovery.rvn --discover

python3 benchmarks/framework/runner.py \
  --manifest target/my-benchmark-build/manifest.json \
  --output target/my-benchmark-results.json \
  --mode jit --rounds 3 --warmups 2 --operations 8 \
  --filter 'Benchmarks.Discovery.Inline(5)'
```

Preparation compiles an inspection artifact, generates registration, recompiles and
verifies final metadata, then builds native artifacts and mode commands. For runtime
data sources it invokes worker `--list` outside measurement. Use fresh output paths.
The manifest captures selectors, commands and hashes. See the
[JSON instructions](../../benchmarks/json/README.md) for mixed manual/discovered setup.

`--mode` is repeatable (`interpreter`, `jit`, `aot`). `--filter` selects one exact
row; omit it to run all manifest cases. `--config` reads a version-1 JSON settings
file. Defaults are overridden by manifest settings, then config, then explicit CLI
flags. Supported `--measurement` values are `startup`, `batch-latency`,
`batch-throughput`, and `first-invocation`. The last requires zero warmups and one
operation. `--timeout` bounds worker waits. See [all limits and configuration
examples](../../benchmarks/framework/README.md#measurement-configuration).

## Interpretation and failures

Version-2 JSON reports retain effective configuration/origins, selected cases, raw
samples, summaries and input provenance. Startup includes setup and JIT work;
prebuilt AOT excludes build time. Batch timing includes correctness checks and
console/pipe transport. First invocation follows registration; it is not guaranteed
cold JIT/parsing. These metrics are not internal operation timing or allocation data.

A non-1 callback result, guest fault, process failure, stderr, bad protocol, timeout,
unknown selector or changed hashed input fails the run. The runner retains failure
information rather than turning it into a valid sample. Each case/mode/round gets
an isolated worker; mode order rotates. Benchmark jobs are not test scheduling jobs.

The current worker is synchronous. Typed-object/collection JSON workloads, internal
monotonic timing, async operations, lifecycle/reset hooks and diagnostics remain
incremental work. Migrate workloads as needed. Existing timings are exploratory;
functional framework checks do not establish performance rankings.

The [scheduler baseline](../../benchmarks/scheduler/README.md) uses a dedicated async
worker over the same external protocol. General async attribute discovery/lifecycle
support is still unimplemented; this worker does not change the synchronous API.

The scheduler preparation adapter also accepts `--registrations` for the
[direct versus captured continuation comparison](../../benchmarks/scheduler/registrations.md).
It uses two dedicated async cases in one assembly, without expanding attribute APIs.
