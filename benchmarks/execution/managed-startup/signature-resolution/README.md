# What does verifier stack-effect resolution need?

For a direct, virtual or Self call, the verifier already has the number of input slots in the reference. It asks the resolver whether the target pushes a result. Even a method returning Void can push a unit value, so deriving this from the return type would be incorrect. Constructors have their own stack rule.

The experiment adds a result projection to the existing resolver. The candidate scan still checks definition identity, import revision and namespace, instance and owner, method and owner arity, the effective return and parameter contract, constraints and ambiguity in their original order. Both full and projected requests use the same indexed lookup when available. Selecting a projection does not add a resolution cache. The existing module-reference and caller-visibility checks still run in their original scopes.

Ordinary candidates with no substitutions to bind, dependent signature or boxed adapter can lend their definition to the projection. The experiment calls the existing substitution operation on **every type operand** using the shared read-only traversal. It compares each result with the original. A changed operand, including a closed function-return projection, requires the existing materializer. A generic method or generic owner goes directly through full substitution. Synthetic function members still use their original contract builders. The projection returns the effective `no_result` flag even on the fallback path.

### Why checking the declaration alone fails

A candidate with the right name can contain an out-of-range method parameter in a body operand. Full resolution reports that error **before** comparing the overload's parameters. A valid explicit definition ID can exclude the faulty candidate before substitution. An invalid return projection in a local also takes precedence over a later body error. Boxed adapters remap branches and sequence points during lowering and can reject either offset. Keeping the original lowering path for adapters preserves these checks. The experiment does not assume that module verification already ran.

The differential regressions compare the complete resolver fault and assert the expected first message. They cover ambiguity, definition-ID selection and rejection, body substitution on a mismatched overload, a projected parameter that becomes a match, an invalid local projection, Void with either stack effect, and a generic adapter with invalid branch and sequence-point offsets. Existing integration suites exercise owner and method substitution, constraints, visibility, references, dependent signatures and typed verification.

All 86 tests in the ten focused suites passed under each policy. The three differential tests passed, including comparing full Fault values. The suites were `overloads`, `generic_methods`, `generic_constraints`, `dependent_function_methods`, `function_kind_constraints`, `function_types`, `type_visibility`, `references`, `typed_verifier` and `verifier`.

## Measurements

| Workload | Full requests, control → projection | Stack-effect requests | Function clones avoided | Nonempty vectors avoided | Instruction slots avoided | Allocation calls saved | Requested MiB saved |
|---|---:|---:|---:|---:|---:|---:|---:|
| entry | 97,827 → 87,287 | 10,540 | 7,737 | 7,056 | 125,356 | 201,275 | 65.35 |
| collections | 97,888 → 87,344 | 10,544 | 7,739 | 7,058 | 125,363 | 201,302 | 65.36 |
| reflection | 98,401 → 87,824 | 10,577 | 7,803 | 7,105 | 125,599 | 202,382 | 65.51 |
| http | 425,660 → 390,566 | 35,094 | 23,934 | 21,732 | 430,772 | 756,672 | 235.78 |

Counts agree between JITs. Each avoided Function clone also avoids cloning its instruction vector, including empty vectors. [Per-trial counters, absolute allocation totals and artifact hashes](trials.jsonl)

| Workload | JIT | Stack-effect resolution CPU (ms) | Typed verification CPU (ms) | Total preparation CPU (s) | Lifetime peak RSS (MiB) |
|---|---|---:|---:|---:|---:|
| entry | eager | 42.3 → 30.7 | 265.9 → 273.5 | 1.387 → 1.418 | 482 → 482 |
| entry | lazy | 42.6 → 27.7 | 269.7 → 249.3 | 1.396 → 1.344 | 495 → 483 |
| collections | eager | 52.9 → 32.9 | 337.8 → 302.9 | 1.741 → 1.742 | 476 → 485 |
| collections | lazy | 53.4 → 41.4 | 328.3 → 368.7 | 1.973 → 2.014 | 485 → 474 |
| reflection | eager | 65.5 → 39.4 | 405.5 → 348.2 | 2.200 → 2.024 | 481 → 501 |
| reflection | lazy | 44.6 → 35.7 | 278.1 → 306.8 | 1.657 → 1.882 | 506 → 496 |
| http | eager | 242.2 → 156.5 | 1,235.1 → 1,107.8 | 177.909 → 145.954 | 1,952 → 1,231 |
| http | lazy | 173.1 → 132.8 | 962.6 → 957.3 | 138.980 → 135.080 | 1,816 → 2,141 |

The timing table shows full → projected results, using medians for the repeated small workloads. Stack-effect resolution CPU fell in all eight workload/engine comparisons. HTTP saved 85.7 ms in this query on eager JIT and 40.4 ms on lazy JIT. These savings are too small to explain the multi-second differences in whole preparation. Whole-process RSS also moved in opposite directions between the HTTP engines. The reproducible result is the reduction in construction and allocation work. This evidence supports testing the richer signature consumed by typed argument-flow analysis next. The result projection remains experimental.

Across 28 fresh processes, all 14 pairs produced byte-identical selected modules and reports, including identical hashes across engines for each input. Collections produced `8128`, reflection produced `Weight`, empty entry exited silently, and all four HTTP processes served `Hello, Ada!`. The reflection warning and the four HTTP warnings retained their order.

## Measurement boundaries

The same release executable handles both policies. Each trial starts a fresh process. Empty entry, collections and reflection each use two pairs per JIT in reverse order. HTTP uses one pair per JIT with opposite starting orders, private loopback ports and a checked response. The [fingerprinted inputs](inputs.json) come from the managed-startup suite. Each pair compares complete serialized selected modules and reports byte for byte, plus ordered console warnings. The runner records their hashes and verifies the managed output.

Total preparation starts in the command handler and ends when closed-world selection returns. Typed CPU and allocations sum complete calls to the typed verifier's `analyze` during that interval. Resolution CPU surrounds only stack-effect requests, including fallback, with the same process clock on both paths. These are inclusive, overlapping scopes. Dynamic-access analysis also calls the verifier to record instruction effects outside the typed-verification timer. The HTTP eager pair saved 223.59 MiB inside typed verification and another 12.19 MiB across the rest of preparation. [Instruction-effect consumer](../../../../src/dynamic_access.rs) The resolution clock and operation counters are enabled in both configurations. Small CPU differences can reflect instrumentation or machine load. Regression builds overlapped some small-workload runs and the first HTTP control. Peak RSS is the process high-water mark through exit or the HTTP response, including audit serialization and native compilation. Cumulative requested bytes count allocations and reallocations at their requested sizes.

The full-request counter counts calls through `vm::resolve`; locally scoped internal-call searches can enter the candidate scan directly. Candidate clone counts cover both substitution maps in that scan, including candidates that later fail overload matching. Each map clones a Function and its instruction vector. A nonempty vector owns a buffer. Instruction counts are slots copied, independent of additional allocations owned by instructions. Borrowed candidates and resolution requests have different denominators.

## Resolver consumers

| Consumer | Information consumed | Implication |
|---|---|---|
| Verifier stack height | Effective no-result flag | Covered here. |
| Verifier argument flow and typed stack | Effective parameter and return types, out and conditional-out positions, receiver and parameter mutability, constructor and function-contract classification | Candidate for a richer borrowed signature view. Preserve access to flags used by flow analysis. |
| Linked call and accessor binding | Definition ID, with import scope and the local internal-call rule | Candidate for an identity projection through the same resolver. |
| Module reference and access checks | Defining module, function-object owner, visibility and exposed signature types | Keep caller scope at the access check. A definition ID by itself is insufficient. |
| Reachability | Initial inspection of synthetic function contracts, then concrete targets whose bodies enter the graph | Distinguish the inspection from the subsequent body scan before changing this caller. |
| Explicit interface mapping | Definition ID and closed owner for slot equality. Other dispatch paths return the chosen implementation. | An identity projection for slot comparison must retain the closed owner. |
| Reflection, frontend getter binding and worker callback validation | Accessor visibility, signature and implementation flags. Some paths also build callable descriptors or pass the function onward. | Inspect the downstream consumer before projecting. |
| Dynamic-access analysis | Annotation requirements use declaration metadata. Backing-field recognition matches instructions in the resolved getter. | The getter analysis needs its specialized instructions even though it never executes them. |
| Structural composition analysis | Queues resolved functions for later inspection of body operands in a generic context. | Signature-only results cannot support this inspection. |
| Managed host invocation and interpreter | Validated target, ABI and executable body | Continue to supply an implementation. |

[Verifier](../../../../src/verifier.rs) · [Linked binding](../../../../src/library.rs) · [References](../../../../src/references.rs) · [Access](../../../../src/access.rs) · [Reachability](../../../../src/reachability.rs) · [Host invocation](../../../../src/program.rs)

## Reproduction

Apply [probe.patch](probe.patch) to a disposable checkout of `576d4673a` with `git apply --unidiff-zero`. Build with `cargo build --release -p neoclr-codegen`. Run [measure.py](measure.py) with the suite's `--out`, `--sdk`, `--host`, the instrumented `--codegen` and a new `--results` file. The patch also contains the differential tests. Run `cargo test --release -p neoclr --lib stack_effect_resolution_tests`. The timing, allocator and policy switch are confined to this benchmark build.
