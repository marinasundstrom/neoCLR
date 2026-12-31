# What a callable descriptor can establish before Main

The current native backend consumes a single selected module. Its function rows serve three jobs: naming methods, describing their calling convention and providing executable instructions. An indirect call consequently depends on a table whose construction can require discovery of many methods the application never calls. The forwarding experiment separates these jobs for a small static generic family.

## Audit of the actual first log

After the shared original load checks passed, the audit borrowed the bound source metadata to calculate reference instruction effects. It kept the three application bodies under test separately, emptied all 9,282 function rows in that private snapshot, and repeated the same verifier operation on each subject against the declarations. It compared reachability, pops, pushes and receiver types at every instruction offset. All 281,102 table instructions were absent on the second pass. The 1,519 source type rows, including layouts and interface contracts, remained available. The snapshot is discarded. It is never handed to the native backend.

| Method | Instructions with matching effects | Dependencies visible to the caller |
| --- | ---: | --- |
| Generated async entry | 5 of 5 | Direct calls to Main, DrainEntryTasks and GetResult |
| Authored Main | 5 of 5 | Construct its closure, bind Invoke, and call Start<Int32> |
| Invoke containing the first log | 163 of 163 | 28 direct calls, 4 function bindings, 4 virtual calls and 2 constructors. Its first two instructions load the message and call WriteLine. |

The four virtual call sites in the logging method illustrate the boundary. The original type contracts suffice to verify their stack effects. Actually invoking one needs a receiver-specific native target. An executable entry also needs the closure layout, native call convention, root slots and the task host. The audit verifies the whole caller; it does not execute a logging prefix while the rest of the method awaits verification.

The audit emitted its result at **3.60 seconds** after launch. This includes shared source loading and verification and the diagnostic comparison. The first actual application log arrived at **150.27 s**, the listener at **159.59 s**, and the first verified response at **166.81 s**. The first branch used three string helper implementations, the second added one, and neither repeat materialized another. All four malformed source images preserved their original first diagnostic and failed before the audit. This single run establishes feasibility of checking these callers against declarations. The current backend still requires global preparation before it can invoke them. [Input hashes, call-site identities, failure controls and actual milestones](entry-audit-results.json)

Reproduce the audit with the same fixture and matching native host used for the [admission run](admission.md#reproduction), passing `--policy demand --entry-audit` to `measure.py`. The uninstrumented matched runs remain the basis for comparing application latency. The [40-request warm profile](runtime-costs.md) covers the same two branches.

## Why the four expensive phases are connected

| Phase | Current dependency | What changes with admitted descriptors |
| --- | --- | --- |
| Generic specialization | Rewriting a direct call resolves a closed method instance. Its body ordinarily enters dependency discovery, which can introduce further types, receivers and callees. | A checked definition and argument tuple can supply a callable slot and effective ABI. Binding a direct edge can stop there. This is demonstrated by the conditional HTTP route. |
| Dispatch selection | The selector walks selected bodies, tracks candidate receivers, adds compatible implementations, and repeats until adding targets introduces no further dependencies. Those targets become rows in the execution image. | A direct call needs no virtual-target inventory. A virtual call still needs a verified slot contract and the correct implementation for its actual receiver. Deferring that lookup requires a stable type and slot identity, and a way to publish the implementation without renumbering existing slots. This experiment handles direct calls. |
| Assignability | The reflection binder translates selected reflection services into native helpers. Selecting the assignability service currently triggers all-pairs evaluation over the projected type inventory. | Method descriptors alone leave this cost intact. The query service must be able to answer individual pairs against verified immutable relationship metadata. Invalid ancestry, substitutions, variance or compositions covered by load-time diagnostics must still be rejected before Main. |
| Projected-module validation | Selection changes identities and call operands, specialization substitutes types, and native adapters can change representation. The backend constructs a verification projection and loads and checks it as a module. | A source proof can cover unchanged facts. A generated body still owes proofs for its relocated operands, stack/argument flow and native representation. Independent publication is possible for the admitted forwarding subset. The root and virtual-dispatch obligations for arbitrary framework code remain open. |

The dependency is visible in the [specializer](../../../../runtime/codegen/src/specialization.rs), [fixed-point selector](../../../../runtime/codegen/src/selection.rs), [reflection binder](../../../../runtime/codegen/src/reflection_metadata.rs) and [verification projection](../../../../runtime/codegen/src/object_upcasts.rs). The all-pairs helper and the fixed-point selector consume the same closed type population for different reasons. Removing a caller’s need for a closed callee body does not automatically remove either consumer.

## When evidence is needed

| Boundary | Required evidence |
| --- | --- |
| Load, before application effects | Assembly identity and revisions, valid references and visibility, well-formed type relationships, and the original source verification results, including the first error in unused code. Preserve source errors in their existing order. A dependent substitution that can introduce a mandatory load error must be discharged here or covered by an invariant established here. |
| Admit a callable | Original definition identity, closed type arguments, effective receiver and signature, applicable constraints, and an ABI and entry identity that remain stable. In the supported family the callees receive the same type argument, with no new constraints, and the only admitted concrete argument types are string and Int32. |
| Publish an implementation | Check each relocated call against its intended definition and closed context. Verify the actual closed stack flow, build frame and GC maps, lower native code, validate frame budget and applicable stores and imports, and install the address only after successful finalization. |
| First dynamic use | Resolve receiver-specific dispatch or an assignability query from validated relationship metadata. Preserve exact-interface precedence, ambiguity and negative results. The HTTP experiment does not yet execute virtual dispatch this way. |

A test deliberately redirects a closed call to another valid function with the same signature. The typed verifier still accepts the body. The source-binding check rejects the redirection. Changing the stack argument to the wrong type is independently rejected by the typed verifier. These checks cover separate obligations, and neither proves arbitrary compiler transformations correct. [Publication checks and regression](../../../../runtime/codegen/src/jit_admission.rs)

## Compatibility boundary

Moving an existing required load diagnostic past the first log is observable. A generic method definition passing its open checks does not by itself prove every closed substitution, layout or backend lowering is admissible. For unsupported shapes the experiment keeps the ordinary path or rejects the experimental profile. A general JIT needs explicit evidence for those obligations before it can move an error boundary. AOT can retain whole-graph closure and share the same source checking, identity, ABI, and publication checks where they apply.

## The next execution boundary

Use the real asynchronous application entry as the next producer of native code. Give the entry compiler a validated load-set identity, its own body, stable descriptors for direct callees, and just the type layouts required for its own arguments, locals and live references. Each descriptor needs a resolver that can supply an implementation later. Native type handles, dispatch slots and root layouts must remain valid when more methods arrive. A slot vector published only after selecting the entire module would preserve the existing barrier.

Gate this slice on the first *real* application log, listener and first complete response. Check whether the time saved before the log reappears between log and listener or on the first request. Repeat both branches to check the warm path. Use corrupted images to verify failure before any observable application effect. Reserve the production and AOT policies as controls.

Final focused validation passed two descriptor tests, five LazyJIT tests and 35 specialization tests. One pre-existing opt-in timing probe was skipped.
