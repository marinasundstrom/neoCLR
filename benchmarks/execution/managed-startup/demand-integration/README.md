# Demand-driven JIT integration

This branch runs the real Shipping application from its verified load set. The production LazyJIT remains available in the same executable. The integration uses a mixed tier. It compiles reached application methods to native continuations and executes framework methods through the source host. Both tiers share traced managed frames.

The [warm execution profile](warm/README.md) follows this baseline through repeated Shipping home pages and quotes, and measures experimental framework publication policies.

For current CLI selection, supported hosts and qualification, see the [integration assessment](readiness/README.md). The launch flags below describe the historical controls.

## What was integrated

Original-scope binding and verification run before the first application instruction. Source validation borrows equivalent normalized rows and asks the authoritative resolver for the declaring identity when that suffices. Resolution falls back to materialization when processing the body can change the first diagnostic. Application instructions, including unused constructor calls, still contribute obligations to framework verification.

Direct calls, constructors and function bindings carry a load-local method identity and effective ABI. The first reached application frame verifies the closed body, binds its call operands, publishes code and retains that implementation for subsequent calls. Conditional forwarding uses this ordinary mechanism. The integer instantiation can remain absent until its route executes. Publication is serialized by the owning managed execution thread. The four-client test exercises overlapping cold requests in that scheduler. Cross-thread publication into a shared native code arena remains outside this implementation.

The integration drops the named-method allowlist, identity-leaf shortcut, detached forwarding recipes and preallocated template cross-product. Disk-backed scalar validation proofs also stay in the historical experiment. The [branch inventory](branches.md) identifies every tip and commit, including independent work. The original reports and fixture drivers remain available alongside this directory. To reproduce a historical policy, check out its recorded revision.

Both policies use the existing explicit-load-set CLI and accept the same frozen command. With `NEOCLR_DEMAND_ASYNC_ENTRY=1` and `NEOCLR_JIT_LAZY=1`, codegen hands the verified source program to the mixed tier before the closed-image selector. The production control proceeds through projection, selection and the lazy compiler worker.

## Qualification

The focused HTTP run compares six valid load sets and six invalid ones with recorded reference outcomes. It checks ordered verification-report digests, the first diagnostic, absence of publication on malformed inputs, application-introduced constructor obligations, native publication order and response bodies. Four concurrent cold requests exercise the same branch. The alternative generic branch and integer instantiation remain unpublished during those requests. Subsequent requests exercise both.

Shipping uses the frozen application, framework assemblies, reflection roots, HTML and localization assets, plus the existing PostgreSQL rate database on loopback. Each response must match its recorded SHA-256. The quote posts a 2.5 kg parcel to Sweden and must render SEK 120.00. Each fresh launch serves the first home page and quote, repeats both, alternates another 32 requests and then accepts four overlapping requests. The driver terminates only its own child process after verification.

## Scope of the result

Both controls receive the same reflection-root manifest. Production also runs closed-image retention analysis and emits its DAM2001/DAM2004 warnings on Shipping. The mixed tier keeps loaded source metadata available for reflection and does not produce that projection report. The diagnostic equivalence gate covers original-scope verification and the ordered malformed fixtures. This run qualifies the Shipping quote path and its dependencies. Sign-in, shipment registration, multi-process deployment, and native framework coverage beyond the measured routes remain separate qualifications.

## Measured results

All five integrated runs used the same executable, host library, managed images, reflection roots and assets. Both configurations exercised the same PostgreSQL rate. Each ran alone on a private port. Local test/build activity overlapped part of the counter-enabled runs. The final two ran serially without allocator or production publication probes. These are individual observations on a shared macOS ARM64 machine.

| Run | First managed witness (s) | First log / listener (s) | Home (s) | Quote (s) | Sustained home / quote median (ms) | Process CPU (s) | Peak RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|
| demand-1 | 5.62 | 7.29 | 7.58 | 8.46 | 256 / 664 | 25.73 | 682.72 |
| production-1 | 255.06 | 273.87 | 281.84 | 285.69 | 7 / 20 | 272.06 | 3,270.06 |
| demand-2 | 3.71 | 5.20 | 5.46 | 6.10 | 239 / 626 | 22.55 | 687.22 |
| plain-production | — | 225.64 | 233.56 | 237.39 | 7 / 21 | 237.57 | 3,482.88 |
| plain-demand | 3.71 | 5.17 | 5.43 | 6.08 | 240 / 629 | 22.57 | 691.67 |

Times to log, home and quote start at process launch. Sustained medians are request durations. CPU and peak RSS cover the complete run through the four-client batch. Full per-request durations and fingerprints are in [results.json](results.json).

| Milestone | Demand descriptors | Materialized identities | Framework methods executed | Observed dispatch pairs | Demand native bodies | Production native bodies | Rust calls, demand / production (millions) | Requested GiB, demand / production |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| listener announcement | 120 | 1,600 | 1,283 | 188 | 23 | 1,526 | 50.91 / 1208.75 | 12.29 / 772.91 |
| first page | 159 | 2,178 | 1,837 | 235 | 37 | 2,141 | 52.91 / 1214.78 | 12.64 / 775.54 |
| first quote | 282 | 2,813 | 2,425 | 278 | 67 | 2,805 | 57.92 / 1218.59 | 13.48 / 777.23 |
| repeat quote | 282 | 2,813 | 2,426 | 279 | 67 | 2,807 | 64.95 / 1218.60 | 14.67 / 777.23 |
| sustained | 282 | 2,813 | 2,426 | 279 | 67 | 2,807 | 177.33 / 1218.60 | 33.66 / 777.23 |

Demand counts are distinct identities, call operands and reached contract–implementation pairs. Materialization includes resolver temporaries after preflight. Framework execution counts distinct prepared source bodies. Production closes the frozen graph before execution, materializing 12,868 callable bodies. Its recorded interface dispatch table contains 599 contracts and 2,556 targets, including unexercised targets. The native production engine serves these requests without the source execution tier.

The mixed tier substantially reduces time to the first real page and database result. Its sustained request cost is considerably higher. The next qualification target is the frequently executed framework path between the published handler and the PostgreSQL response. The steady-state measurements make this a stronger candidate for broader native coverage than another isolated linker optimization. First application output is still above the sub-second objective.

The focused constructor suite passed 11 tests and the LazyJIT publication/trampoline suite passed four. A broader library run had 469 passes and 16 failures. The same 16 tests failed with identical diagnostics on unmodified main (463 passes). The raw failure names and messages are in the results file.

## Reproduction on macOS ARM64

Build the standalone executable with the validation and allocation instrumentation enabled. The historical Cargo feature name is retained for compatibility with the fixture drivers.

```sh
cargo build --release -p neoclr-codegen --features experimental-framework-facts
directory=benchmarks/execution/managed-startup/demand-integration
python3 "$directory/focused.py" --out "$HTTP_SUITE" --sdk "$SDK" \
  --codegen "$CODEGEN" --host "$HOST" --work "$NEW_FIXTURE_DIRECTORY"
python3 "$directory/shipping.py" --mode demand --input-dir "$FROZEN_INPUTS" \
  --binary "$CODEGEN" --host "$HOST" --assets "$SHIPPING_ASSETS" --dest "$NEW_OUTPUT"
```

The focused driver needs Python's cbor2 module. The Shipping driver verifies the frozen managed inputs before launch and records the executable, host and asset digests. Use a fresh output directory for each run. Switch the mode to `production` for the closed-image control. Add `--counters` for cumulative Rust allocator requests and per-publication production counters. The allocation probe excludes allocations performed by the separate native host library and PostgreSQL. Peak RSS covers the process.

The Shipping application first writes to stdout when it announces its bound port. This single line supplies both the first application log and the listener announcement. The first successful HTTP exchange independently confirms service. The diagnostic witness brackets managed execution differently in each engine. Demand reports when its first native continuation returns to the managed frame. Production reports the second cold body publication, by which point the first managed caller has run. These witnesses are upper bounds on first instruction time.
