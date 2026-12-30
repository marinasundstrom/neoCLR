# Allocation sites during empty-entry preparation

An empty managed entry selected one function. Preparing it requested **3,866,917,385 bytes in 11,890,116 Rust allocations** on each JIT. About **54%** of requested bytes were attributed to method resolution. On stacks inside `vm::resolve`, cloning an instruction vector accounted for an estimated **1,595–1,614 MiB**. This points to a different experiment from removing the identity maps in the validators: determine which consumers of a resolved method actually need an owned, substituted body.

## Where the allocations occurred

The measured region starts in the native command handler, includes assembly reads, metadata decoding, original-scope linking and verification, selection and report construction, and ends when preparation returns. Native compilation and managed execution follow. This scope includes input decoding, which the older 3.65 GiB [combined-link measurement](../combined-link/README.md) excluded. Subtracting these two totals would mix scopes.

The allocation counts and total requested bytes are exact for the instrumented region. Attribution by operation is sampled. Each sample has one owner: the nearest named neoCLR function outside generated trait and container implementations. Thus a function clone inside a resolver called from the verifier is charged to resolution. Each engine used a different sampling offset. The table shows the largest named operations; the [complete profile](results.json) includes the remaining categories and the top 25 sites for both bytes and calls.

| Operation | Eager estimated MiB | Lazy estimated MiB | Eager estimated calls |
|---|---:|---:|---:|
| Method resolution | 1,998.5 | 1,991.0 | 5.24 million |
| Scope normalization | 492.5 | 492.5 | 1.29 million |
| Native linking and report construction | 195.0 | 197.0 | 0.49 million |
| Constraint checking | 136.5 | 153.0 | 0.86 million |
| Typed body verification | 129.5 | 119.5 | 1.25 million |
| Structural composition checks | 118.5 | 118.0 | 0.31 million |
| Native decoding and structural checks | 88.5 | 88.5 | 0.36 million |

### Resolution and repeated requests

Two instructions in the measured ARM64 resolver call distinct specializations of `Function::map_types`. Together they accounted for about 1,954 MiB on eager JIT. The two sampled return addresses, adjusted to the calling instruction, are `resolve+0x524` and `resolve+0xe74`. The checked-in data uses return address minus one for symbol lookup. Both stacks contain the function rewriter; instruction-vector clones beneath them dominate. This attribution includes copying instructions and their nested data. It does not measure live body size or how much could be eliminated.

The source checks member identity, owner and method arguments, substitutes generic types, lowers interop, checks parameters and constraints, and detects ambiguous overloads. Those checks establish which target is valid. Several consumers then inspect only a signature or flag. Direct callers observed in empty entry included access validation (about 385–392 MiB) and verifier stack-effect calculation (94–98 MiB). Some candidates may be materialized before the parameter comparison rejects them. Actual execution can require a substituted body. [Resolution](../../../../src/vm.rs) · [Signature access](../../../../src/access.rs) · [Stack effects](../../../../src/verifier.rs)

A separate diagnostic counted exact `FunctionRef` values during each validation or verification call on a single immutable module. Both engines reported identical counts. On the 4,243-function linked input:

| Scope | Requests | Distinct references | Repeat requests | With definition ID | Distinct with ID |
|---|---:|---:|---:|---:|---:|
| Linked validation | 35,486 | 4,470 | 31,016 | 1,022 | 268 |
| Typed verification | 42,853 | 3,050 | 39,803 | 42,473 | 2,968 |

An explicit definition ID identifies a declaration; closed owner and method arguments, signature validation and invocation shape still matter. These are exact repeats within each individual scope. The audit discarded its set after each call, never answered a lookup and did not run in either measured binary. It counted `vm::resolve` only. To reproduce, apply [the audit patch](resolve-audit.patch) by itself, build the release executable and run [resolve_audit.py](resolve_audit.py) with the same SDK and host. [Raw counts](resolve-audit.json)

### Normalization, temporary copies and structural checks

In scope normalization, the two largest eager sites requested approximately 244 MiB below a module clone and 208 MiB below the subsequent per-function mapper. The linker needs distinct scoped and relocated identities. The normalization pass first clones the source module and then replaces each cloned function with another mapped copy. The native linker also normalizes the source metadata and the joined execution view separately. Investigate consuming an already-owned copy only where both its pre-normalization contents and its failure semantics can be preserved. [Normalizer](../../../../src/scope.rs) · [Native linker](../../../../runtime/codegen/src/linking.rs)

In structural composition validation, two eager sites account for about 111 MiB: one clones the function and another maps the temporary after clearing constraints. The exclusion of bounds affects which methods enter structural checking. The [separate coverage investigation](../dynamic-access/README.md#why-structural-composition-needs-its-own-experiment) records the cases to preserve. This profile includes the cost of the existing implementation.

The verifier also allocates for stack and local dataflow states, and constraint checking constructs traversal state. These serve correctness requirements. Attribution alone cannot establish that their lifetimes are excessive. The same applies to the source metadata snapshot used for reflection and identity restoration.

## Framework size and execution demand

| Input | Selected function rows | Excluded function rows | Exact calls | Requested MiB | Previously compiled lazy managed bodies |
|---|---:|---:|---:|---:|---:|
| Empty entry | 1 | 4,643 | 11,890,116 | 3,687.78 | 1 |
| Empty entry, add unused DI abstractions assembly | 1 | 4,929 | 12,484,191 | 3,845.46 | — |
| Hello World | 4 | 4,640 | 11,916,832 | 3,691.64 | 3 |
| Collections | 15 | 4,630 | 11,947,736 | 3,709.83 | 11 |
| Reflection | 57 | 4,590 | 12,115,776 | 3,734.03 | 39 |

The baseline supplies the 11,884,968-byte System.Runtime assembly and its 164-byte system seed. Adding the 807,066-byte DI abstractions assembly to the *same* empty program cost 594,075 additional calls and 157.68 MiB, with exactly one function still selected. With the original framework, switching to the reflection workload cost 46.25 MiB more than empty entry and selected 56 additional functions. These are isolated examples, not growth coefficients. Excluded rows can still matter to verification, overload resolution and reflection. Compiled body counts come from earlier matched application runs; this allocation probe ends before compilation. [Application and compilation measurements](../results/measurements.md)

## Next experiment and CoreCLR comparison

Start with one inspection consumer of the resolver. Measure the stack-effect call path with a signature-only result, including non-generic references, closed owners, explicit definition IDs, ambiguous candidates and failing body substitutions. Compare the diagnostics and the complete selected module before deciding which work may move to materialization. A failure previously exposed by walking a body must still surface at the required boundary. Measure whole preparation again before extending the change. The larger resolver total is an upper bound on the traffic around the resolver, not a projected saving.

The earlier local CoreCLR entry reached exit in 31 ms with default settings and 48 ms with ReadyToRun disabled. The corresponding measured JIT method-load counts were 18 and 2,013. ReadyToRun moves some native compilation to publication; precompiled framework libraries can be reused by applications. Those measurements do not identify a CoreCLR counterpart to neoCLR's resolver copies. A subsequent comparison should distinguish cross-application preparation from per-application validation and from work deferred to first execution. [Local comparison](../results/measurements.md) · [Microsoft's ReadyToRun overview](https://learn.microsoft.com/en-us/dotnet/core/deploying/ready-to-run)

## Method and reproduction

Apply [the allocation probe](probe.patch) to production revision `2b88a3ebb` in a disposable checkout, with `git apply --unidiff-zero`. Build a release `neoclr-codegen`. Pass `--out`, `--sdk`, `--host`, `--codegen` and `--stacks` to [capture.py](capture.py). [summarize.py](summarize.py) accepts `--codegen`, `--stacks` and `--results`. Use the same executable for symbolization. The [earlier input manifest](../read-only-validation/inputs.json) identifies the SDK, host and additional DI assembly.

The probe samples each 512 KiB of cumulative requested bytes and each 4,096 calls. Large single requests receive all the byte intervals they cross. Reallocations count once at the new size. Storage for the sampling buffer is reserved before counting begins. Stacks are captured in-process and symbolized offline using Mach-O load addresses and the release symbol table. Inlined operations can appear under their enclosing symbol. Estimates have sampling uncertainty, especially for smaller sites. The binary's exact request totals describe Rust allocator traffic, not native system allocations, peak RSS, retained memory or CPU savings. Stack capture runs are independent of the dynamic-access timing binary.
