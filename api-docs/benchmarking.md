# Neo.Benchmarking contracts

<a id="raven-benchmark-helpers"></a>

<a id="raven-benchmark-helpers-development"></a>

For a first benchmark, follow [Benchmark a Raven application](/raven/benchmarking.html). This page covers attributes, worker execution and measurement. [Browse the Neo.Benchmarking API](/docs/api/Neo/Benchmarking/).

The host prints `Finished in:` and records elapsed seconds in the JSON report’s `durationSeconds`. This covers runner preparation and worker rounds, including worker startup. Project compilation happens before the host starts.

## Attributes

The discovery attributes derive from `System.Attribute` and target methods.

- `BenchmarkAttribute()` or `BenchmarkAttribute(description: string)` marks an
  accessible nongeneric module function returning `int` or `Task<int>`. In either case the success token is `1`.
  `Description: string { get; set; }` defaults to empty. Named Description is
  supported. The marker may occur once; it does not alter the qualified selector.
- Repeatable `ArgumentsAttribute` supplies one complete row per annotation.
  Constructors accept `(int)`, `(string)`, `(bool)`, `(int, int)`, `(int, int, int)`,
  `(string, string)` or `(string, int)`. Types and arity must match exactly. Null,
  general attribute arrays, Type values and arbitrary combinations remain gaps.
- Repeatable `ArgumentsSourceAttribute(methodName: string)` names an accessible
  parameterless nongeneric module function returning `T[]` for a benchmark taking
  one `T`. Unqualified names resolve in the benchmark's module; qualified names
  resolve in the same assembly. Sources must return 1–10,000 rows deterministically.
  Provider arguments, sequences, async providers and tuple spreading remain gaps.

These names follow [BenchmarkDotNet](https://benchmarkdotnet.org/articles/features/parameterization.html).
They are distinct from similarly named testing attributes. No TUnit or
BenchmarkDotNet library dependency is introduced.

## Discovery and worker

With the `Neo.Benchmarking.SourceGenerator` compiler plugin, call `RegisterDiscoveredBenchmarks(suite: BenchmarkSuite)` once. Every `[Benchmark]` module function in the project contributes its qualified selector and a typed callback. Inline rows and array sources follow the same naming rules as metadata discovery. Registration evaluates each source and captures the individual values before worker warmup. [Project setup and example](https://github.com/marinasundstrom/neoCLR/tree/main/tools/benchmarking#compile-a-benchmark-suite)

Metadata discovery emits typed Raven registrations without invoking attributes,
sources or benchmark bodies. Invalid signatures/data and duplicate rows fail and
remove stale outputs. Source templates are marked `dynamic: true` in the inventory.
Runtime registration calls sources once, capturing each input for reuse during
warmup and measurement. Mutable workloads must account for this reuse. `SetLifecycle` supplies per-worker setup and validation.

The generator emits typed function references or typed calls for argument rows.
The suite selects a registered callback by name and invokes it directly. Metadata
discovery is an optional build-time registration path with the same invocation semantics.

For an asynchronous or mixed suite, register once and `await suite.RunAsync(arguments)`
from async Main. Manual registration uses `AddAsync(name, operation)`, optionally
followed by categories and traits. Each warmup, calibration and measured operation
finishes before the next starts. A cancelled task, fault or non-1 token fails the worker.
In steady-state mode the reported overhead comes from awaiting a completed control
task. Elapsed time includes suspension and resumption. Synchronous cases in mixed
suites use their ordinary synchronous measurement loop.

The public `BenchmarkSuite.Add(name: string, operation: () -> int)`
registers a unique nonempty selector and callback. Each invocation must return `1`;
any other value or fault fails the process. Inline selectors append `(values)` and
source selectors append `/Qualified.Provider[index]` with zero-based indices.
Source row identities therefore depend on order.

`BenchmarkSuite.Run(arguments: string[])` takes an exact selector, warmup count
(0–10,000), and operation count (1–10,000). Unknown selectors or invalid counts fault.
Alternatively `--list` emits registered names between `NEOBENCH/1 CASES` and
`NEOBENCH/1 END`. The preparation tool uses listing outside measurement for source rows.
Normal worker output has READY, BEGIN, END and checksum lines. Registration precedes
READY, warmups precede BEGIN; the host measures external batch time, including pipe
transport and correctness checks. This is not internal operation timing.

See the [tested source](https://github.com/marinasundstrom/neoCLR/blob/main/benchmarks/framework/Discovery.rvn)
and [runner configuration and limitations](https://github.com/marinasundstrom/neoCLR/blob/main/benchmarks/framework/README.md).

See the [benchmarking project guide](https://github.com/marinasundstrom/neoCLR/blob/main/tools/benchmarking/README.md)
for preparation, runner commands, configuration and result interpretation.

## Descriptive identifiers (development)

Use `[Benchmark]` with a concise, stable backtick function name where the name
already describes the workload. For example, the discovery sample declares
``func `Sum a sequence of integers`() -> int``. Optional Description overrides
remain supported in discovery manifests; worker registration and exact filtering
continue to use qualified function names, not descriptions.

The unreleased compiler is required. The adapter quotes complete function names,
including spaces, Unicode and periods, and resolves data providers by their logical
names without source backticks. Renaming changes selectors, IDs and ordinal order;
record old/new selectors when comparing historical benchmark results. Native
metadata already supports these names. See [source limitations](testing.md#escaped-names-and-source-adapters-development)
and the three-mode qualifier `benchmarks/framework/validate_names.py`.

The discovery sample's renamed selectors are `Benchmarks.Discovery.Sum` →
`Benchmarks.Discovery.Sum a sequence of integers`, `Benchmarks.Discovery.Inline` →
`Benchmarks.Discovery.Add café. 世界 😀`, and `Benchmarks.Discovery.FromSource` →
`Benchmarks.Discovery.Accept source rows`. Its provider is now
`Benchmarks.Discovery.Inputs with spaces. λ`; argument values and source indices
are unchanged. These are qualification workloads, not new performance evidence.


## Engine selection

The [execution preparation tool](https://github.com/marinasundstrom/neoCLR/tree/main/benchmarks/execution) builds one worker for the interpreter and JIT by default. Repeat `--mode` during preparation to select `interpreter`, `jit`, or host-native `aot`. The console native profiles cover macOS ARM64, Linux x64 and Windows x64 and require the matching toolchain. The runner defaults to the prepared commands, rotates engine order, and reports startup and batch samples per engine. An explicitly requested engine requires a command in the manifest.

### Measuring steady-state work

Select `--measurement steady-state` in the benchmark runner to measure a batch
with the worker’s monotonic clock. After setup and warmup the worker doubles
the batch from the requested operation count until it reaches 10 ms or 10,000
operations. JSON retains the actual count, 100 ns elapsed ticks, empty callback
control ticks and a short-batch flag. The primary metric is elapsed ns/op with
the callback overhead included. Process startup is recorded separately.

Use `suite.SetLifecycle(setup, validate)` for work that belongs outside the
measured batch. Calibration invokes the workload, so each invocation must be
repeatable. The worker checks every invocation’s correctness token.

The final console table shows the parameterized selector, engine, median and
range for the selected metric. `--baseline jit` adds each median divided by
the JIT median for the same case. The notes flag short steady-state batches
and ranges wider than 20% of the median. All individual samples remain in JSON.

### Selecting categories and traits

Apply `[Category("cpu")]` for a label and `[Trait("size", "small")]` for a
key/value pair. Both attributes are repeatable. All inline and provider rows
inherit their method’s labels. Manual registrations accept arrays of category
names and `key=value` traits after the callback.

Pass `--category cpu --trait size=small` to the host runner to measure
the intersection across the selected engines. Either flag also works alone.
The host asks the worker for matching registrations before scheduling timed
jobs. To inspect them directly, pass `--list --category cpu --trait size=small`
to a worker. Keys and values use exact, case-sensitive matches. The first
equals sign separates the key from the value.
