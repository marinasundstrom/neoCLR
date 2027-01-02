# Which validation callers need an owned method?

Start with signature-access validation. After resolving a call, `access::validate_types` reads the owner, parameters and return type in order and checks their visibility from the calling module. Its existing authoritative selector could return a borrowed declaration for 31,768 of 51,234 requests (62.0%) on the frozen Shipping worker. The other 19,466 returned owned methods. The access decision must still be made separately for each caller.

## Cost by caller

| Caller | Requests | Resolver errors | JIT CPU, ms | Interpreter CPU, ms | Allocation calls | Requested MiB | Borrowed results |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Instruction call / callvirt / newobj | 50,783 | 0 | 278.1 | 311.2 | 4,221,357 | 1,513.1 | 31,389 |
| Signature access | 51,234 | 0 | 279.0 | 295.3 | 4,270,793 | 1,525.4 | 31,768 |
| Second newobj resolution | 13,194 | 0 | 91.7 | 100.8 | 1,662,959 | 850.3 | 5,467 |
| Interface members | 6,397 | 1,133 | 26.4 | 26.6 | 465,448 | 111.7 | 4,932 |
| Composition bodies | 558 | 0 | 8.1 | 9.2 | 95,376 | 19.3 | 18 |
| Property accessors | 2,181 | 0 | 5.3 | 6.0 | 47,867 | 12.1 | 2,001 |
| Callable binding | 451 | 0 | 3.2 | 3.7 | 49,480 | 12.3 | 379 |
| Custom attributes | 752 | 0 | 1.1 | 1.0 | 12,662 | 2.2 | 752 |
| Self and explicit contracts | 7 | 0 | 0.0 | 0.0 | 172 | 0.0 | 6 |
| All callers | 125,557 | 1,133 | 692.9 | 753.9 | 10,826,114 | 4,046.5 | 76,712 |

Resolver calls accounted for about 52% of measured linked-validation CPU on JIT and 51% on interpreter. The two CPU-only runs per engine ranged from 669–717 ms on JIT and 699–809 ms on interpreter. Both engines performed the same counted work. The three largest callers accounted for 96% of resolver allocation traffic. The 1,133 lookup errors occurred during interface implementation search, including retries with the canonical member name. All eight workers passed. The audit agreed on the exact fault for every unsuccessful search.

## Where a borrowed declaration fits

1. **Signature access.** Use the existing candidate selector with borrowing enabled. Hand its effective declaration to the existing visibility check while the module is borrowed. The selector still visits candidates in order, honors definition and import scope, and propagates the first fault. For a known nongeneric definition with no substitution, dependent signature or boxed adapter, it checks *all* operand shapes before borrowing. An unsafe operand falls back to the full mapper. A losing overload's invalid body can fail before a later candidate matches, so matching parameters or an existing definition ID alone is insufficient.
2. **Call instructions.** Another 31,389 of 50,783 lookups returned a borrowed declaration. This consumer also reads abstract and virtual flags, receiver and visibility information, constructor ownership and explicit interface mappings. Interface-helper classification can inspect whether the body is empty. A borrowed method row supplies these facts. A view containing only parameters and return type would be insufficient.
3. **Constructor re-resolution.** Each of the 13,194 `newobj` checks first resolved the target as an ordinary instruction and later invoked the same resolver again. A separate experiment could pass the first resolved method to the existing constructor-body check, then run the concrete-owner check and the original access check in their current order. This would also cover the 7,727 second lookups that had to materialize. The measured 850.3 MiB and 92–101 ms are the cost of the repeated resolver itself; the constructor checks still have work to do.
4. **Other consumers.** Property accessors compare the effective return and definition module/revision. They fit borrowing, with a much smaller cost. Composition validation queues resolved bodies to inspect executable operands and transitively resolve calls. Interface selection may return an implementation body and retry after a lookup failure. Keep their existing ownership and error-handling contracts for the initial experiment.

The eligible count is a count of selected rows. It does not measure saved CPU or bytes. The borrowed selector still has to examine candidates and prove the operand mapping is unchanged. Expensive generic owner/method substitutions, dependent returns, tuple reconstruction, synthetic function contracts and boxed-argument adaptation can require owned results. The recommended first change is confined to signature access; benchmark it independently against this control.

## Verification and reproduction

The measured baseline is `eede73cc7` on macOS ARM64. The frozen DLL, private library and manifest hashes match the [worker inventory](README.md#measurement). Each launch validated 1,876 types and 11,004 methods and passed the 23 in-process requests in `shipping.forms`. All runs were fresh and serial.

Apply the [diagnostic patch](resolver-profile.patch) to the baseline using `git apply --unidiff-zero`. Build the optimized host and codegen binaries with `cargo build --locked --release -p neoclr -p neoclr-codegen --bins` and install them together in a private copy of the worker SDK. Run the [prebuilt worker](../README.md#prebuilt-worker-control) with the selected engine. Set `RESOLUTION_PROFILE` to `cpu`, `alloc` or `audit`. The [per-launch measurements](resolver-sites.csv) use file and line numbers in the instrumented build.

- CPU measures process CPU across each general resolver invocation inside `validate_linked`, through return of the owned result. The enclosing validation measurement includes probe overhead. Returned-method disposal by the caller, access checks, constructor postconditions, reference binding outside this phase, typed verification and test execution are outside the resolver timers. There were no nested resolver calls in the measured scope.
- Allocation runs count calls and cumulative requested bytes on the resolving thread. Reallocation counts its new requested size. Live memory and managed GC require separate measurements.
- Audit runs retain production resolution as authoritative. For each request, the probe also calls the existing selector with borrowing enabled and compares the serialized method or the complete error. Serialization covers the fields consumed by signature access. It omits runtime-only fields such as instantiation arguments and trusted adapter markers; this audit qualifies no new executable-body or adapter policy.
- Four focused resolver tests passed for import and definition identity, local internal-call selection, losing-candidate body errors and ambiguity, and generic boxed-adapter branch errors. The valid caller-context fixture and three malformed variants also produced identical CLI output, exit status and ordered diagnostics in control and audit modes, including the substitution error that precedes a later bound failure.

The [constructor reuse qualification](constructor-reuse.md) measures the first implementation against this control.

The [borrowed signature-access qualification](resolved-signatures.md) compares both changes with their immediate predecessors and the original linked-validation baseline.
