# Borrowing operands in dynamic-access analysis

The analyzer walks reachable bodies to discover which annotated generic arguments require reflected members. Its callback updates a retention report and returns the first invalid contract. The previous callback also cloned the operand and returned it to a whole-function rewriter. Subsequent control-flow analysis reads the original function, the contract and the accumulated report. It never uses the mapped result. Production now calls the same borrowed visitor as the access, reference and linked signature validators.

The visitor passes each original operand to the existing recursive type-argument checker. Both the token flag and ordinary operand cases previously used the same callback. The underlying traversal checks the dependent signature after the locals and return operand and before instruction operands. The regression puts an annotated constructed type inside an array local, verifies the retained constructors, then introduces a malformed generic parameter ordinal and a malformed function shape. Moving the operand from the local into the body changes which fault is reported first under both policies. [Implementation and regressions](../../../../src/dynamic_access.rs)

## Preparation measurements

| Input | JIT | Reachable function visits | Analysis CPU, map → borrow (ms) | Allocation calls saved | Requested bytes saved |
|---|---|---:|---:|---:|---:|
| entry | eager | 1 | 3.376 → 3.575 | 6 | 1,091 |
| entry | lazy | 1 | 3.042 → 3.075 | 6 | 1,091 |
| reflection | eager | 51 | 5.356 → 5.077 | 1,085 | 260,202 |
| reflection | lazy | 51 | 5.157 → 4.984 | 1,085 | 260,202 |
| http | eager | 677 | 157.104 → 161.095 | 40,085 | 12,521,004 |
| http | lazy | 677 | 152.214 → 152.677 | 40,085 | 12,521,004 |

| Input | JIT | Preparation CPU, map → borrow (s) | Original allocation calls | Original requested GiB |
|---|---|---:|---:|---:|
| entry | eager | 1.346 → 1.333 | 11,890,124 | 3.601 |
| entry | lazy | 1.125 → 1.153 | 11,890,124 | 3.601 |
| reflection | eager | 1.437 → 1.492 | 12,116,864 | 3.647 |
| reflection | lazy | 1.496 → 1.461 | 12,116,864 | 3.647 |
| http | eager | 160.696 → 144.916 | 550,398,323 | 82.675 |
| http | lazy | 114.157 → 123.691 | 550,398,323 | 82.675 |

The first table reports median phase CPU. The HTTP phase-only repeat favored borrowing in one of four eager pairs and two of four lazy pairs. The two full HTTP comparisons also moved in opposite directions for total preparation CPU. The evidence supports removing the discarded allocation, but does not establish a CPU or startup improvement. The control-to-visitor allocation differences in the total preparation scope matched the phase differences on all three inputs. [HTTP phase repeats](http-phase.jsonl)

The probe starts total preparation at entry to the native command handler and stops when the selected module and report return, before JIT body compilation. That includes input decoding. The nested analysis scope wraps the complete call to `analyze_with_roots`, including reachability, fixed-point iterations and flow analysis. Interface and override diagnostics are merged afterward and are included in total preparation. Allocation calls include reallocations at their new requested size. RSS and managed allocations are different measures.

Both JIT policies use the same release executable and identical load sets. Four fresh-process pairs per engine ran on empty entry and reflection, alternating the order. The larger HTTP application ran one pair per engine, with eager starting with the original implementation and lazy starting with the visitor. Runs used local loopback and verified the HTTP response. Timing ends before serializing audit artifacts. The machine was shared and some builds and stack-profiling diagnostics overlapped the HTTP runs. [Probe](probe.patch) · [Raw trials and hashes](trials.jsonl)

Reachability still resolves call targets and clones a resolved function into a one-item vector before deciding whether to enqueue a definition. A virtual call can take the diagnostic-only branch after that copy. This is a separate candidate: count the copies and measure the caller before changing it. The comparison above preserves that behavior.

## Why structural composition needs its own experiment

The initial scan in `validate_surface` deliberately clears generic bounds before checking for compound operands. A bound constrains possible instantiations and does not, by itself, introduce union or intersection storage into an ordinary method. A full borrowed walk would include that bound and could select the compound-only path, introducing new diagnostics. A narrower walk could skip visiting the constraints at their existing point in the shared inventory, while still validating the dependent function shape. It must keep visiting after the first compound is found so later traversal errors retain their precedence.

Two further walks have different contracts. The inherited-context check validates all operands, including bounds. The single-instruction fallback retains the dependent shape and boxed-argument type even after clearing owner, parameters, locals, return, constraints and explicit implementations. Walking just the instruction could change the error surfaced for those retained fields. Exercise a bound-only compound, a substitution that introduces compound storage, malformed dependent shapes, and a compound inside an instruction reference before changing either path. This investigation changes none of them. [Structural validator](../../../../src/compositions.rs) · [Constraint regressions](../../../../tests/composition_constraints.rs)

## Reproduction

In a disposable checkout of `dad2445bb`, apply `probe.patch` with `git apply --unidiff-zero` and build `cargo build --release -p neoclr-codegen`. Pass the startup suite's `--out`, `--sdk`, `--host`, the instrumented `--codegen` and a fresh `--results` path to [measure.py](measure.py). Each pair compares the complete selected module and selection report byte for byte, and compares ordered console warnings. The report contains both inferred dynamic-access rows and diagnostics and the final reflection policy. The HTTP workload uses its actual reflection configuration. The production library has no comparison switch.

For the repeated HTTP analysis-only runs, apply [phase-only.patch](phase-only.patch) on top of the comparison probe, rebuild, and run [http_phase.py](http_phase.py) with the same arguments. This diagnostic stops immediately after the complete dynamic-access call, before native selection. Each process rebuilds the actual joined HTTP input. It serializes the analyzer result after the phase timer and compares it across processes. These repetitions supplement the full runs for phase CPU only.

The reflection app retained public properties (mask 512) on one type and had one diagnostic. HTTP reproduced four diagnostics in order, and both policies served `Hello, Ada!` on both JITs. Empty entry retained no rows and had no warnings. All six workload/engine pairs produced identical selected modules and reports. The HTTP hashes also match the [previously qualified output](../read-only-validation/http-smoke.json).

The 38 dynamic-access tests passed against the original mapper and the production visitor. The shared traversal regression, the codegen test for explicit invocation versus metadata-only roots, and 79 composition and constraint tests also passed.
