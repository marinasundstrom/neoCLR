# Verified call descriptors in the HTTP benchmark

Historical experiment at `96e3e2ca1`. To run its original switches and fixtures, check out that revision. The [integration qualification](../demand-integration/README.md) describes the current baseline.

The previous first-call experiment deferred native publication while both closed identity methods still acquired executable IL during linking. This experiment uses the same HTTP assembly. One handler calls the identity function with a string. The other handler is registered and reachable, but its integer call never executes. Membership in the selected graph and ownership of executable IL can therefore be tested independently.

## What the loader proves

After decoding the application, the opt-in recognizes the exact open declaration of an ownerless, unconstrained static identity function. Its one parameter and its return type must both be method parameter zero. It must load argument zero and return, with no locals, native imports, interop adapter, or output obligations. The experiment allowlists the name in the root assembly. Name matching alone cannot establish the proof. Other bodies continue through ordinary validation.

The descriptor records the validated body shape in memory. All descriptors of that shape expose the same two immutable instructions for inspection. No serialized flag grants this proof. During original-scope admission the normal overload, access, stack and type checks still run. During closed specialization the binder still selects the definition and checks the argument and constraints. The descriptor path substitutes the signature and omits body transformation and dependency discovery for the leaf. An identity has no outgoing calls, allocation, type initialization or typed IL operands.

The existing selected method row carries the effective signature and supplies the backend calling convention. The first-call plan binds the original module, revision and method row to the closed arguments. The worker resolves through that identity, checks the ABI against the admitted signature, then creates the executable instruction vector for the first caller. Only that worker lowers the body and publishes executable code. An uncalled descriptor has an ingress slot but owns no closed IL or private native body.

## What still blocks entry

| Consumer | Information this experiment supplies | Remaining dependency |
| --- | --- | --- |
| Caller verification and overload resolution | Closed signature, definition identity and available substitution | Original-scope verification still checks all method declarations and callers before application side effects. |
| Dependency discovery and dispatch selection | Stable method row and proof that this body has no outgoing edges | The selector still visits both identities and repeats discovery when new host roots require a second pass. |
| Selected-module verification and stack analysis | Borrowed open instruction sequence with the closed parameter and result types | These validators still visit the two instructions. Arbitrary methods can have substitution-dependent operations and errors. |
| ABI, GC and call entry | The selected index, scalar or managed-reference ABI, stack information and stable ingress address | The application still prepares method rows, stack plans and trampolines before any caller executes. |
| First executable call | Descriptor and admitted ABI | Native lowering needs an owned closed implementation, which is constructed once on the compiler worker. |

The storage experiment uses the existing Function metadata row to avoid a new linked-image format. Metadata, parameter arrays and closed generic arguments still occupy memory. The shared instruction slice represents a known identity recipe. It cannot describe arbitrary symbolic bodies, reflection-visible dispatch, constrained calls or substitutions that change reference layouts. Moving those behind first use would require independent summaries of dependencies and of every validation obligation currently discharged while processing their bodies.

## Measurements

One serial launch per policy used the same release executable, native host and managed inputs. All times are seconds from process launch. CPU is cumulative process CPU. The first publication is the entry-body handoff, before transfer into managed code. The first application log is a later observable boundary in the async entry path.

| Milestone | Control elapsed / CPU | Descriptor elapsed / CPU | Managed bodies compiled, both |
| --- | ---: | ---: | ---: |
| Entry body published | 152.02 / 151.66 | 154.52 / 153.61 | 1 |
| First log | 152.08 / 151.72 | 154.57 / 153.66 | 29 |
| Routes registered | 161.13 / 160.72 | 163.48 / 162.56 | 1,067 |
| Listener | 161.59 / 161.18 | 163.97 / 163.03 | 1,219 |
| First correct response | 169.02 / 168.59 | 171.23 / 170.28 | 1,998 |
| Second correct response | 169.15 / 168.71 | 171.36 / 170.41 | 2,044 |

The final selector reported 9,205 entries in each run, fixed from entry through both responses. The specialization counters below include repeated passes separately. Resolutions count requests to the specialization resolver. Visited rows count distinct instances in that pass, including roots. The generic column includes instances with owner or method arguments. Full transformations count visits that took the existing function-transformation path, including ordinary functions. These counts describe the linker; native publication is measured separately.

| Pre-entry pass | Resolution requests | Visited rows | Generic instances | Full transformations, control | Full transformations, descriptors |
| --- | ---: | ---: | ---: | ---: | ---: |
| Initial | 64,068 | 8,044 | 5,163 | 8,044 | 8,042 |
| With additional host roots | 64,080 | 8,047 | 5,165 | 8,047 | 8,045 |

Four body transformations were eliminated across two passes. Both closed signatures remained selected. Through entry and listener, neither closed identity owned an instruction vector. At the first response the descriptor worker had resolved, materialized and published the string instantiation exactly once. It also resolved and published the ordinary punctuation helper. At the second response these counts were unchanged, even though 46 other managed bodies had been published. The integer descriptor had zero execution resolutions, materializations and publications at every measured boundary. Both complete responses were HTTP 200 with `Hello, Ada!`.

This workload demonstrates a deterministic change in pre-entry work and no demonstrated latency gain. A single instrumented pair cannot establish a regression either. The unchanged resolution requests and selection counts show why widening the allowlist alone is unlikely to meet the startup goal. A more informative next experiment would use one forwarding generic method with a real outgoing call and prove that its dependency and substitution checks can be discharged without eager body discovery. [Input fingerprints, counts and diagnostics](verified-descriptor-results.json)

## Load failures

Four malformed HTTP images exited with status 1 before the first log. The control and descriptor modes produced byte-identical diagnostics for each image. An invalid local on the unvisited route failed local validation. A mismatched closed argument on that route failed overload resolution. An invalid argument index in the open identity definition prevented descriptor recognition and failed ordinary validation. When both the open definition and the unvisited route were damaged, the argument-index error still took precedence.

## Reproduction

Build the code generator and HTTP fixture as described in the [first-call experiment](README.md). Run the local driver serially with the same executable and inputs. Use `--experiment --counts` for the previous first-call policy and add `--descriptors` for the candidate. Both runs count successful native publications. The counts include startup and HTTP work, exclude generated host glue, and add trace I/O, so timings should be compared only within this pair. Generate the damaged inputs with `invalid.py` and use `--invalid` with both policies. The shared server and tunnel are outside this fixture.

The focused specialization suite passed 35 tests, including a storage check that requires zero instruction-vector capacity on the selected closed row. One pre-existing test was ignored. The four LazyJIT publication and trampoline tests passed. Run these with `cargo test --release -p neoclr-codegen --lib specialization::tests` and `cargo test --release -p neoclr-codegen --lib jit::lazy::tests`.
