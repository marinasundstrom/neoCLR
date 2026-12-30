# Borrowing effective signatures for verifier argument flow

An output argument can initialize a local, sometimes only along the true branch of a Boolean result. The verifier needs the resolved callee’s parameter positions and passing modes to establish that fact. For an instance call it also needs to account for the receiver. This experiment measures the cost of constructing the callee’s complete function to answer those questions.

Both configurations run the same verifier and authoritative resolver. Both already use the [stack-effect projection](../signature-resolution/README.md). Only the argument-flow and typed-call consumers switch between owned and borrow-eligible results. Every query still performs candidate selection at the same point in verification. This permits an incremental comparison with the earlier experiment.

## Results

| Workload | Flow requests | Borrowed results | Materialized results with borrowing | Function clones avoided | Instruction slots avoided | Allocation calls saved | Requested MiB saved |
|---|---:|---:|---:|---:|---:|---:|---:|
| entry | 24,631 | 16,952 | 7,679 | 16,952 | 294,481 | 431,709 | 151.94 |
| collections | 24,640 | 16,956 | 7,684 | 16,956 | 294,495 | 431,763 | 151.95 |
| reflection | 24,705 | 17,008 | 7,697 | 17,084 | 294,967 | 433,923 | 152.27 |
| http | 82,134 | 52,539 | 29,595 | 53,473 | 1,066,670 | 1,648,436 | 571.35 |

The control materialized every flow result. Operation counts and allocation savings agree between JITs. Each avoided function clone also avoided cloning its instruction vector. [Absolute counts, requested bytes, timings, diagnostics and artifact hashes](trials.jsonl)

| Workload | JIT | Flow-resolution CPU (ms) | Typed-verification CPU (ms) | Total preparation CPU (s) |
|---|---|---:|---:|---:|
| entry | eager | 70.8 → 47.0 | 279.7 → 233.1 | 1.413 → 1.334 |
| entry | lazy | 66.3 → 46.6 | 261.3 → 229.3 | 1.345 → 1.306 |
| collections | eager | 64.8 → 50.6 | 256.6 → 252.7 | 1.413 → 1.400 |
| collections | lazy | 71.2 → 54.0 | 280.8 → 271.8 | 1.557 → 1.628 |
| reflection | eager | 70.6 → 48.5 | 276.7 → 242.4 | 1.593 → 1.472 |
| reflection | lazy | 71.6 → 48.8 | 281.8 → 243.7 | 1.554 → 1.553 |
| http | eager | 295.6 → 236.3 | 999.9 → 993.9 | 148.766 → 201.884 |
| http | lazy | 460.7 → 267.9 | 1,587.9 → 1,223.6 | 249.578 → 191.776 |

CPU values are medians for the repeated small workloads and one pair per engine for HTTP. The HTTP comparison eliminates over a million copied instruction slots. Its whole-preparation CPU varies by tens of seconds, while the timed flow-resolution operation costs less than a second. These trials establish deterministic allocation savings and a narrower measurement of resolution work. They do not establish a whole-app startup speedup. The view remains a benchmark prototype.

Across 28 fresh processes, all 14 module/report pairs matched byte for byte. The per-workload hashes also matched the earlier stack-effect qualification. Both policies reproduced the reflection warning and the four HTTP warnings in order. Empty entry exited silently, collections returned `8128`, reflection printed `Weight`, and all four HTTP processes served `Hello, Ada!` on loopback.

## What the view exposes

The verifier can read the effective parameters, return type, no-result flag, receiver mode, readonly parameter indexes, unconditional outputs and conditional outputs. The view delegates argument type construction and function/interface classification to the existing methods. Its constructor predicate uses the verifier’s existing name check; the verifier still checks the receiver, declaring type and permitted constructor chain. The view does not expose a body or an unbound definition ID.

For an eligible candidate, slices and types refer to the module’s definition. The resolver still visits type operands in order and performs the established substitution. Borrowing requires identical operands. Generic owners, generic methods, changed projections, dependent signatures and boxed adapters use the existing materializer. Synthetic function contracts own the result of their contract builder. Thus an invalid body substitution, adapter branch or sequence point can still fail before overload matching finishes. Module and access checks retain their original scope.

The pre-call flow check uses the view for direct, virtual, constructor and Self references. Direct and virtual typed calls also use it to check inputs and produce the return stack type. Self-specific dispatch and constructor materialization keep their additional validation paths. The constructor tracking pass still checks when the base constructor must run and which fields have been initialized. The stack-height consumer reads the same view’s no-result flag. Each consumer makes its own request. Argument-vector construction, lookup frequency and metadata layout are held constant.

## Regression checks

Each policy passed 165 integration tests and six focused unit tests. The new tests compare the view to the full resolved function field by field, verify that an ordinary parameter slice points into the declaration, and exercise an owned generic substitution and a synthetic function contract. A caller with a readonly-argument violation followed by an incompatible argument type reports the same first fault, classified as InvalidProgram at instruction 2 of `Caller`.

The other three unit tests exercise candidate substitution, ambiguity, explicit IDs and adapter failures. The 14 integration suites cover Boolean and union outputs, reference-slot initialization, readonly forwarding, constructor chaining, Self, interfaces, generics, dependent functions, function types, visibility, overloads and typed verification. Run the tests once with `SIGNATURE_ONLY=1`, then again with `FLOW_BORROW=1` as well.

## How to reproduce

In a disposable checkout of `11f49cd33`, apply the [stack-effect probe](../signature-resolution/probe.patch), then [this experiment](probe.patch), both with `git apply --unidiff-zero`. Build the release `neoclr-codegen` executable. Use the [paired runner](../signature-resolution/measure.py) from the commit containing this report with `--argument-flow --out ... --sdk ... --host ... --codegen ... --results ...`. In the trial data, `signature: false` selects materialized argument flow and `signature: true` enables borrowing. Both set `SIGNATURE_ONLY=1`. The [input fingerprints](../signature-resolution/inputs.json) identify the assemblies, reflection roots and host.

Each workload runs locally in fresh processes. The runner reverses the order on the second small-workload pair and between the eager and lazy HTTP pairs. Total preparation starts at the native command handler and ends after the complete selected module and report return. Audit serialization and native body compilation occur afterward. Typed-verification CPU sums calls to the verifier’s analyze entry point. Flow-resolution CPU includes candidate selection, fallbacks and the result counter. The separate stack-effect clock uses the same process clock. These inclusive scopes overlap. Dynamic-access instruction-effect analysis can invoke the same verifier code outside the typed-verification timer.

Clone counts cover candidate substitution maps. A successful query may inspect more than one candidate before producing a single result. Allocation counters include reallocations at their new requested sizes. The raw trials also include elapsed times and process-lifetime peak RSS. Timing comparisons use the same release executable, counters and clock calls on both paths.
