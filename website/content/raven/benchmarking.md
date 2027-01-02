# Benchmark a Raven application

Use Neo.Benchmarking to measure the cost of a repeatable operation. In the [parcel-count sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli/parcel-count), one operation calculates the cartons required for twelve different order sizes.

## Define the work to measure

The file in `benchmark/` uses the same packing function as the application:

```raven
{{PARCEL_COUNT_BENCHMARK}}
```

Each of the twelve orders fits into one carton. The benchmark returns `1` when the total is twelve. Any other return value fails the run, so an incorrect calculation cannot produce a successful timing result.

## Run and read the measurement

Use the standalone Neo CLI with a development SDK containing Neo.Benchmarking. From the parcel-count project root, select the category declared on the function:

```sh
neo benchmark --category packing
```

Look for `CountCartons`, the execution engine and the path to the JSON report. Each measured operation includes the loop and its result check. To compare a change, repeat the same benchmark with the same engine, inputs and settings, then compare the medians and the spread across samples.

See the [benchmarking contracts](/docs/benchmarking.html) for warmup, parameter rows, engine comparisons and the metrics each run records. To check a packing rule with a single input, [write a test](testing.md).
