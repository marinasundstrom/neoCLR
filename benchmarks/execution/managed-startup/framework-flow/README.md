# Which framework proofs survive an application edit?

Historical experiment at `e86951a24`. To run its original switches and fixtures, check out that revision. The [integration qualification](../demand-integration/README.md) describes the current baseline.

This experiment reuses ordinary typed IL flow for 42 methods in one frozen System.Runtime assembly. The consumer is the [conditional HTTP app](../forwarding-descriptors/executing-entry.md) running on the experimental macOS ARM64 mixed tier. All other validation runs in its original order, including for unused code. The executable contains the same native framework coverage in every trial.

## Startup result

Keep this policy experimental. Among 4,206 System.Runtime method rows, 7 leaves and 35 direct-call forwarders qualified. The original typed analysis of those 42 methods took **0.113 ms of process CPU in total** in the diagnostic build run. Even free artifact lookup would recover very little of the startup budget at this coverage.

| Unchanged app, fresh process | First application log | Listener | First correct HTTP response | Original-scope CPU | Typed verification CPU |
| --- | ---: | ---: | ---: | ---: | ---: |
| Direct validation | 3.600 s | 4.598 s | 4.857 s | 2.507 s | 0.867 s |
| Reuse | 3.704 s | 4.687 s | 4.949 s | 2.508 s | 0.862 s |

Medians of two serial pairs in alternating order after the edit and rejection tests. The direct first logs were 3.595–3.605 s and the reuse logs were 3.694–3.714 s. The separate first-ever direct/build/restart sequence coincided with other local build activity and logged at 4.198/6.874/7.371 s. Those observations are retained in the data and excluded from the alternating comparison. The roughly 5 ms difference in total typed CPU exceeds the measured cost of the eligible analyses and cannot be attributed to skipping them. The 1.00 s target remains open.

| Cost of the evidence | Observation |
| --- | --- |
| Identity check on restart | 100.04 ms median process CPU, including 33.81 ms for System.Runtime and 66.20 ms for the verifier executable. |
| Construct and publish | In the allocation run, forming witnesses consumed 1.617 ms CPU and 736 allocations requesting 182,431 bytes. Serialization and publication took 0.603 ms CPU and 12 allocations requesting 10,444 bytes. Identity checking and the original analysis are separate. |
| Load and validate receipt | 0.129 ms median CPU. The allocation run recorded 15 allocations requesting 17,223 bytes. Reconstructing witnesses cost another 1.635 ms CPU in that run. |
| Retention | File size 3,136 bytes. Record-vector capacity was 4,608 bytes when building and 9,216 bytes while checking and collecting hits; excludes the header, path and temporary buffers. The verifier drops both vectors before entry publication. |
| Allocation traffic | Direct typed verification requested 2,792,913,708 bytes in 13,299,209 calls. Reuse requested 2,792,948,333 bytes in 13,298,026 calls. The identity check separately requested 22,270,725 bytes, mainly to read the executable. Original-scope validation requested 8,695,730,697 bytes in 24,915,022 calls in all three allocation runs. |

The full series comprised 40 process launches. Valid pairs matched the complete ordered verifier report, native publication sequence and all three HTTP results. All six malformed application inputs failed before entry with the same first diagnostic. A bad single-row stack result with an otherwise valid checksum forced one fresh proof. A change to the framework image or either compatibility version forced all 42. A symlink in place of the receipt was left intact and could not suppress a guest error.

**Next experiment.** Instrument the existing per-source normalization and reference-use loop for System.Runtime alone. Separate the cost of constructing normalized copies from the cost of resolving calls, types and access checks. Then test whether the same ordered references can be inspected from already-normalized source rows, while still resolving application-sensitive edges against the current load set. The earlier mixed-tier profile measured roughly 814 ms for this loop across all sources. That is an upper bound for the whole loop, not a projected saving for one dependency. Continue to verify every original input before Main. [Original validation profile](../forwarding-descriptors/prepublication.md)

## What survives

| Obligation | Evidence | Lifetime |
| --- | --- | --- |
| Flow through a straight-line scalar leaf | Exact producer image, source definition and normalized method. Each push and the return must use the exact scalar storage type. | Application bodies and combined definition indices may change. |
| Flow through a straight-line direct static call | The leaf evidence plus the resolved callee’s stable definition, generic context and effective ABI. The normal resolver computes that witness again. | An application edit may preserve the proof. A different target with an identical signature invalidates it. An unsuccessful guard returns to the verifier at the same method. |
| Structure, accessibility, original-scope reference binding and constructor use | Validated in the current load set. Added construction may require a new initialization proof, even from an unused caller. | Recomputed at every load. Constructor-mode analysis is separate from ordinary flow. |
| Executable materialization | Closed substitutions, publication-time binding identity, frame and GC obligations of the implementation. | Checked by the existing mixed tier when it publishes each implementation. No executable evidence is persisted. |

The file key contains the exact framework image hash, evidence format, runtime contract, verifier schema and executable fingerprint. A producer row identifies the method within that module and revision. The ordered verification report takes the current combined index at use time. Reuse excludes locals, branches, generic methods, mutation, layout, instance receivers, exception paths and conversions requiring knowledge of type relationships. It does not claim that a whole assembly, or even a whole method’s loading and binding, remains valid.

The receipt is private to the local user and experimental verifier. A checksum detects accidental corruption. A party that controls the verifier’s private directory is inside this trust boundary. Loading checks ownership, permissions, size, row order and checksum. Each hit also checks its method, call witness, stack depth and reachable count. An invalid or inaccessible file leaves original verification in force. New receipts publish by rename after typed verification succeeds.

## Edit and failure probes

Each valid launch serves complete responses for both greeting branches and the edited endpoint. The harness compares the full ordered function-report digest with an independent fresh verification of the **same input**. The first log, listener and first response use external monotonic timestamps. The driver also checks the actual result of the edited method.

| Change | Observable check |
| --- | --- |
| Edited literal in the application | Endpoint returns 19 in place of 17. |
| Added call to an existing framework constructor | The census includes System.Runtime row 373. A separate cross-assembly test introduces a value-constructor obligation in unused code. |
| Application call rebound to a different generic definition | Endpoint takes the newly selected path and returns 42. A verifier unit test independently changes the producer row of the callee of an eligible framework forwarder while preserving its signature. |
| Added an application method | Combined framework indices shift. The paired fresh report still matches. |
| Changed System.Runtime parameter metadata | The framework image changes, invalidating every receipt row. |
| Invalid unused return or two competing errors | The fresh verifier and receipt path must fail with the same first diagnostic before any application output or publication. |
| Missing untaken call, invalid unused substitution, malformed transitive body and competing failures | Compare both modes against the recorded entry-audit failures. |
| Damaged header, checksum, runtime/version or verifier executable | Rebuild from source. A valid checksum with one wrong stack report should redo just that method. An inaccessible artifact path must preserve the application's diagnostic. |

## Reproducing the measurement

Build neoclr-codegen in release mode with the feature `experimental-framework-facts`. Supply the frozen conditional HTTP suite, SDK and matching JIT host used by the entry experiment. Python requires cbor2. Use a new work directory for each series.

```sh
python3 qualify.py --out "$HTTP_SUITE" --sdk "$SDK" --host "$JIT_HOST" \
    --codegen "$EXPERIMENTAL_CODEGEN" --work "$NEW_WORK_DIRECTORY"
```

The driver runs fresh processes serially on loopback. The timing runs disable allocation counters. Separate diagnostic runs count requested bytes and calls to the Rust global allocator, including reallocations. These totals do not measure live heap or RSS. The original-scope interval covers the load-set constructor up to typed verification. Witness and eligible-flow measurements are nested inside typed verification. Dependency and verifier hashes are nested inside identity checking. These intervals should not be added twice.

The key's runtime and verifier fields are experimental schema constants. Hashing the experimental executable also invalidates proofs when a verifier implementation changes without a schema bump. Host ABI support and entry publication remain the responsibility of the running host. A hit makes no assertion about host capabilities. The local cache is for the single frozen module identity in this experiment.

The edited constructor in the HTTP fixture is `FieldOffsetAttribute(Int32)`, a reference-type constructor. Its presence tests the discovery step. The regression in [constructors.rs](../../../../tests/constructors.rs) separately exercises a value-type constructor whose receiver is uninitialized. With an unchanged framework and an added call in an unused application method, fresh verification must now reject the framework constructor. This is a concrete reason to preserve the construction-mode pass after retrieving an ordinary-flow proof.

The stored rows include numeric constants, math forwarders, two console overloads and the two-string Concat overload. The [qualification data](results.json) lists all 42 by stable producer row and proof kind, the input fingerprints, ordered report and native-publication digests, and per-launch measurements. Run `report.py --work "$NEW_WORK_DIRECTORY" --sdk "$SDK" --output results.json` after qualification to reproduce it.
