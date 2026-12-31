# Where a generic call can stop discovery

Historical experiment at `671605263`. To run its original switches and fixtures, check out that revision. The [integration qualification](../demand-integration/README.md) describes the current baseline.

The [callable admission follow-up](admission.md) tests this boundary on both branches of the running HTTP application.

This local HTTP application has two closed uses of a conditional forwarding method. `Forward<string>` handles requests. The registered, unvisited route uses `Forward<int>`. Each arm calls a different generic method. Both callees call `Pick<T>`, which chooses between two different input values. The test visits one string branch twice and then the other. The expected responses are `Hello, Ada!`, `Hello, Ada!` and `Hello, other!`. [Raven application](Main.rvn)

## Four points at which to stop

All runs begin with the normal original-scope admission of the application and its dependencies. The specializer uses the existing overload resolver, definition binding, generic constraint checks and substitution logic. The frontier applies to direct static generic calls within the configured origin assembly. The fixture includes a managed reference and an integer ABI. It has no identity-body recognition rule.

| Policy | What happens when the specializer encounters a call |
| --- | --- |
| Observe | Bind the closed target and visit its body through the normal worklist. |
| Resume | Bind the same target, queue its identity separately and process independent pending methods. Drain the queue before receiver and dispatch discovery. The usual verifier, GC analysis and compiler consume the resulting complete graph. |
| Cut at a symbolic call | Bind the closed arguments and reserve a canonical declaration row. Keep the symbolic generic operand in the caller and leave the callee body absent. Try the normal closed-world selector. |
| Cut at a signature row | Use the same bodyless declaration and rewrite the operand to its closed row. Run the existing typed stack and argument-flow analysis on each real forwarding caller. Submit the selected module to executable admission. |

The cut policies are diagnostics. They can never publish an incomplete image, even if a future verifier accepts one. Their private declaration rows carry the canonical method ID, effective parameter and result types, calling shape and visibility. Their instruction vectors are empty. The probe excludes unsupported reference modifiers, interop adapters and constrained target signatures. The original source declarations and the results of original-scope validation remain available. No descriptor is trusted from an input image.

## Which information the caller consumes

1. **Symbolic edge.** The open template refers to the target definition with the caller's method parameter. The conditional contributes two possible outgoing edges, irrespective of which branch a request takes.
2. **Effective signature.** In the closed string caller each target takes two strings and returns a string. The corresponding integer caller has two integer arguments and an integer result. This resolution establishes a row identity without scanning the target instructions.
3. **Validation.** Original-scope verification includes untaken branches and unrelated methods. The closed caller's typed dataflow can then inspect both branches against bodyless declarations. A successful per-caller check does not confer permission to execute a target.
4. **Closed implementation.** Preparing an executable method requires substituting and inspecting its actual body. Only this step reveals the outgoing calls to the shared `Pick<T>` in the closed traversal. Both complete policies eventually do this before entry.
5. **Machine code and publication.** The ordinary LazyJIT publishes the methods that execute. The second branch first gets native code when the other name is requested. The integer methods never receive native code in any exercised route.

## Local HTTP measurements

Both executable policies used one serial fresh-process launch with the same fingerprinted executable, host and managed inputs. Seconds are cumulative from process launch. CPU readings measure process CPU. Entries are prepared before the entry-body handoff. Counts exclude native host glue.

| Milestone | Normal elapsed / CPU | Resumed elapsed / CPU | Callable entries | Native managed bodies |
| --- | ---: | ---: | ---: | ---: |
| Entry body published | 152.27 / 151.66 | 151.05 / 150.89 | 9,210 | 1 |
| First managed log | 152.33 / 151.72 | 151.11 / 150.95 | 9,210 | 29 |
| Routes registered | 161.22 / 160.60 | 160.01 / 159.85 | 9,210 | 1,067 |
| Listener announced | 161.68 / 161.06 | 160.47 / 160.30 | 9,210 | 1,219 |
| First response, first branch | 168.94 / 168.31 | 167.71 / 167.54 | 9,210 | 1,999 |
| Repeated response, first branch | 169.07 / 168.43 | 167.84 / 167.67 | 9,210 | 2,045 |
| First response, other branch | 169.08 / 168.44 | 167.85 / 167.67 | 9,210 | 2,046 |

Both policies made 64,076 specialization-resolution requests in the first pass and 64,088 in the second. They visited and transformed 8,049 and 8,052 methods respectively. Each pass bound eight forwarding edges and transformed eight closed helper bodies, four for each type. Those counts were already final at the entry handoff and did not rise during either branch. Queuing the frontier changed discovery order and the private row numbers. It did not remove pre-entry work. The approximately 1.2-second elapsed difference in this single pair does not establish a speedup.

The first request published the string instantiations of Forward, ChooseFirst and Pick. The repeated response published none of these methods. The first request for the opposite branch added only ChooseLast. No integer helper was published. All three responses were verified for status and exact body. [Fingerprints, event histories, stage counts and diagnostics](results.json)

## What could remain unresolved

| Per specialization pass, scoped to the four generic helpers | Normal or resumed | Cut at either boundary |
| --- | ---: | ---: |
| Closed forwarding callers transformed | 2 | 2 |
| Outgoing generic edges bound to effective signatures | 8 | 4 |
| Outgoing generic edges followed to schedule bodies | 8 | 0 |
| Distinct downstream closed implementations visited | 6 | 0 |
| Total closed helper bodies transformed | 8 | 2 |

The visited count removes the duplicate request for each closed Pick shared by its two callers. The cuts retained the four direct callee declarations and never requested either closed Pick. The symbolic policy stopped at the first selector pass because it rejects operands that still carry method arguments. With canonical closed rows, both forwarding callers passed the existing typed verifier across ten instructions and two bodyless call sites each.

The symbolic cut exited after 26.27 s. The closed-row cut completed projection and entered normal LazyJIT admission, then exited after 113.18 s with `ChooseFirst … instruction 0: empty body`. The latter error comes from stack analysis of the callee itself. Caller verification had already succeeded. Neither cut announced a listener, published a native managed method, or served a response. These times measure rejection on valid input under incomplete experimental policies.

Four damaged images were run under all four policies. An invalid target in the conditional branch and an invalid substitution on the unused integer route both failed overload resolution. An invalid argument in the deeper Pick definition failed argument validation. Combining the missing branch target with the invalid Pick preserved the argument error as the first diagnostic. All sixteen launches exited with status 1 before any frontier or managed-entry marker. The focused regressions passed 35 specialization tests and five LazyJIT tests, including the native relocation test. One pre-existing specialization test was ignored.

## Execution policy

The measured separation supports different preparation policies over shared metadata. AOT can retain its whole-program closure and deterministic emission. A JIT could admit validated definitions, bind a stable callable identity and ABI at a call site, and request the target's body and further dependencies when the call executes. The present selector, executable verifier and backend still consume a complete projected module. Rescheduling a worklist inside that model cannot by itself deliver fast startup.

The next bounded experiment should separate executable admission of one method from admission of its callees. Use this same forwarding graph. Admit a caller with a signature-only target and emit its call to a stable resolver entry. Before publishing a target, resolve its relocations, check its own substituted body and frame, and install its GC information. Keep original-scope errors before application side effects. Any substitution failure currently required at load time needs explicit evidence at admission. Use ordinary compiler and GC paths for execution, and fail closed for unsupported obligations. Success would be a correct first response while the untaken string branch still lacks a closed executable body.

## Reproduction

Copy the project and source into a private `SUITE/http` directory. Build with `NeoClrBundleRoot=SDK rvnc neoclr --project SUITE/http/http.rvnproj --no-build-references` and copy `http.reflection.json` next to the DLL. Build the matching release code generator on macOS ARM64. Run `measure.py --out SUITE --sdk SDK --host HOST --codegen CODEGEN --log NEW_LOG --policy POLICY` serially with `observe`, `resume`, `cut` and `rows`. The client connects over loopback. The server and tunnel used for shared testing are independent. Generate the damaged inputs with `invalid.py SUITE DEST` (requires cbor2), and run the same driver with `--invalid` for each one.

## Compiler and runtime boundaries

The isolated Cranelift regression emits native code for a conditional integer caller with declarations for both callees. The object file contains relocations to both undefined symbols. It validates machine-code emission against an ABI, independent of callee discovery. That object is never executed. It does not qualify GC maps or demonstrate that neoCLR can publish that caller in a running application. The HTTP runs use the ordinary managed compiler, reference ABI, GC stack plans, frame checks and publication protocol. [Compiler boundary test](../../../../runtime/codegen/src/jit_lazy.rs)

The closed selector resolves each static call to a selected projection row. It currently rejects symbolic generic call operands. The LazyJIT value backend computes stack flow for every projected row, before building the callable entries and handing off to managed code. A callable reference therefore currently implies a row that can already pass body admission. A future JIT entry could own the identity and ABI independently, and acquire executable admission evidence, relocations and a GC map only before publishing a particular implementation. The AOT selector could continue to require closure before emission. [Closed selector](../../../../runtime/codegen/src/selection.rs) · [LazyJIT lowering](../../../../runtime/codegen/src/values.rs) · [Stack analysis](../../../../runtime/codegen/src/value_profile.rs)
