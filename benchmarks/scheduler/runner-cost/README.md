# Where the async runner spends time

The [migration measurements](../../framework/async-performance.md) used an external clock around four operations after one warmup. Each operation performs 32 sequential awaits. The completed case awaits an already-completed task. The pending case creates a promise, submits a callback and checks that it ran exactly once. All times below are **milliseconds per operation**, including the amortized batch costs.

Six new alternating pairs of fresh JIT processes reproduced the direction of the original comparison. Completed awaits went from 11.03 ms/op in the direct control to 12.64 in the framework (+14.6%). Pending awaits went from 36.95 to 38.02 (+2.9%). The three original pairs had shown +10.0% and +4.6%. All percentages here compare medians of the two arms.

## Attribution with the same compiled workload

An instrumented worker ran the original direct loop and the framework loop in the same process, alternating which went first across six blocks. Both loops emitted the same host-clock markers. A stopwatch in their shared `RunOperation` measured each of the four payloads, excluding the warmup. The table shows framework minus direct after one priming pass. Each cell is the median of six paired differences.

| Where time was measured | Completed | Pending |
| --- | ---: | ---: |
| Entering and returning from the runner's batch helper | +0.175 | +0.290 |
| Starting and reading its discarded guest timer | +0.018 | +0.016 |
| Entire batch boundary, including the two rows above | **+0.197** | **+0.299** |
| Inside the loop, outside the four payload spans | +0.070 | +0.062 |
| All measured time outside the payload spans | **+0.272** | **+0.369** |
| Inside the payload spans, including suspension | +0.496 | −0.391 |

The runner paid the batch-boundary cost once per batch. At four operations that was about **0.79 ms per completed batch and 1.20 ms per pending batch**. This boundary and the time outside the payload spans were more expensive in all six paired blocks for both cases. Callback dispatch, awaiting its result and checking the token all occur within the loop. The probes do not separate those three costs. Independently computed medians can differ from the sum of their components. Marker transport and the guest stopwatch limit the precision of the estimates.

For scale, the original gaps were 1.12 and 1.75 ms/op. The measured excess outside the payload was about a quarter and a fifth of those gaps, respectively. These are comparisons across runs, not an exact partition of the earlier samples. Completed payload spans were longer in all six traced pairs. Pending payload differences ranged from −2.45 to +4.77 ms/op. The workload stopwatch includes time suspended or descheduled. It cannot identify a change in the cost of the scheduler primitive.

## Removing the measurement overhead

The old worker put its BEGIN and END lines around an await of the batch helper. The helper also ran a guest stopwatch, whose result the host-timed path discarded. The fix emits both markers inside that helper, immediately around the checksum-validated loop, and uses the stopwatch only for guest-clock measurements. Warmup and measurement exercise the same compiled loop.

An alternative moved the loop into the caller. In eight counterbalanced, within-process blocks, the already-warm inline alternative saved 1.006 ms/op for completed and 1.424 for pending at count four. An empty completed-task control saved 0.183 at count four and 0.051 at count 64. At count 16 the scheduler results were mixed (+0.603 ms/op saved for completed, −4.916 for pending). A six-block fresh-process comparison rejected this alternative. The completed median was 28.12 ms/op inline, 11.77 with the original framework and 11.30 direct. Pending medians were 44.32, 42.63 and 42.93 respectively. The inline variant warmed the helper but measured a different loop.

Eight further pairs compared the shipped marker change with the original framework. Both ran the identical scheduler assembly in fresh JIT processes. Worker order alternated within each workload.

| Case | Original framework | Fixed framework | Change in median | Paired median (fixed minus original) | Pairs faster after fix |
| --- | ---: | ---: | ---: | ---: | ---: |
| Completed | 12.05 | 11.78 | −2.3% | −0.324 | 4/8 |
| Pending | 39.66 | 40.73 | +2.7% | +0.221 | 3/8 |

The marker change excludes a verified measurement cost. Neither workload showed a consistent end-to-end speedup across pairs, and the pending measurements leave the original 4.6% increase unresolved. Fifteen benchmark host tests passed. Interpreter and JIT checks covered both protocols, mixed suites, zero warmups, bad checksums, cancellation and count rejection. Native macOS ARM64 passed both scheduler cases under both protocols.

## Environment and samples

One Apple M1 host running arm64 macOS 27.0.1. The processes in each comparison ran serially. Other system activity was uncontrolled. During the fresh-process comparison the host reported a one-minute load average of 280. Wall-clock outliers are retained. The interpreter and native runs check functionality only.

The scheduler application was byte-identical across the stock, inline and fixed framework comparisons (SHA-256 `1fe57eaa5b0a8add78317eb1867a179bc712225d8c0972ad57fb532914ef5530`). Each used its own adjacent library. The JIT host SHA-256 was `49098692092f41f0e816fee0c5fddf002678923a63e887e23939625d05d15116` and the code generator SHA-256 was `6c79b719a70f39bd283b05bb9812a5ac9298db6a894844a2c03e3c3a1e5b11c6`.

[Raw samples](samples.csv) are in execution order within each experiment. All time columns are seconds. The `arm` named `candidate` means the inline trial in `confirmation` and the shipped marker change in `followup`. For `ablation` and `edges`, pass 0 primes the paths and pass 1 supplies the reported measurements. The `bare` ablation arm keeps the nested helper but drops its stopwatch. The `entry`, `startClock`, `body`, `stopClock` and `completion` columns partition the host interval. The `payload` column sums the four guest workload spans.

## Reproduce

Use a private copy of a working SDK and an empty directory for builds. The diagnostic patches target commit `4eb216b63`. The shipped runner used here is commit `0730aea12`. To replay the shipped code exactly, stage the final SDK from that revision. Run these commands from the framework repository with `NeoClrBundleRoot` set to the absolute path of the private SDK.

```sh
root=$PWD
work=$(mktemp -d)
git worktree add --detach "$work/baseline" 4eb216b63
diag="$root/benchmarks/scheduler/runner-cost"
compiler="$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll"
mkdir "$work/direct"
git show af4c7ab44:benchmarks/scheduler/StateMachine.rvn > "$work/direct/Work.rvn"
cat > "$work/direct/StateMachine.rvnproj" <<'PROJECT'
<Project Sdk="Microsoft.NET.Sdk">
  <Import Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props" />
  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <OutputType>Exe</OutputType>
    <RavenNeoClrRuntimeAsyncHelper></RavenNeoClrRuntimeAsyncHelper>
  </PropertyGroup>
</Project>
PROJECT
dotnet "$compiler" neoclr --project "$work/direct/StateMachine.rvnproj"
cd "$work/baseline"
project=benchmarks/scheduler/StateMachine.rvnproj
build_worker() {
    python3 scripts/stage-framework-tools.py "$NeoClrBundleRoot" &&
    dotnet "$compiler" neoclr --project "$project" &&
    cp -R benchmarks/scheduler/bin/neoclr "$work/$1"
}
build_worker stock
git apply "$diag/inline.patch"
cp -R "$work/stock" "$work/inline"
python3 scripts/stage-framework-tools.py "$NeoClrBundleRoot"
cp "$NeoClrBundleRoot/sdk/frameworks/Neo.Benchmarking.dll" "$work/inline/"
git restore benchmarks/framework/Worker.rvn
git apply "$diag/ablation.patch"
build_worker ablation
git apply "$diag/edges.patch"
build_worker edges
cd "$root"
cp -R "$work/stock" "$work/candidate"
python3 scripts/stage-framework-tools.py "$NeoClrBundleRoot"
cp "$NeoClrBundleRoot/sdk/frameworks/Neo.Benchmarking.dll" "$work/candidate/"

replay() {
    python3 "$diag/replay.py" --sdk "$NeoClrBundleRoot" --output "$work/$1.jsonl" "$@"
}
direct="$work/direct/bin/neoclr/StateMachine.dll"
stock="$work/stock/StateMachine.dll"
fixed="$work/candidate/StateMachine.dll"
replay replicate "$direct" "$stock"
replay ablation "$work/ablation/Probe.dll"
replay confirm "$direct" "$stock" "$work/inline/StateMachine.dll"
replay edges "$work/edges/Probe.dll"
replay verify "$stock" "$fixed"
```

Each output line records a checksum-verified batch. The Python host timestamps lines from the worker using its monotonic clock. For a paired difference, subtract arms within the same case, batch size and block before taking the median. Divide batch seconds by the operation count and multiply by 1,000 for ms/op. In the phase trace, the guest payload stopwatch includes time suspended during each operation.
