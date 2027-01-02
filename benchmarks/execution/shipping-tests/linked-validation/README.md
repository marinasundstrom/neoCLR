# Which linked checks delay the first Shipping test?

After the interpreter began retaining its first linked program, both execution policies validated the same 1,876 types and 11,004 methods once. On the prebuilt Shipping worker, `validate_linked` took 1.88 s of process CPU on JIT and 2.32 s on interpreter. Each engine requested 6,502,636,198 bytes (6.06 GiB) across 19,102,262 Rust allocator calls during this synchronous check. These are cumulative requests on the validating thread. They do not measure live memory or managed GC.

| Check | JIT CPU, ms | Interpreter CPU, ms | Allocation calls | Requested MiB |
| --- | ---: | ---: | ---: | ---: |
| Method contracts and instruction operands | 567 | 757 | 7,487,553 | 2,644 |
| Access to types and callee signatures | 337 | 376 | 4,282,385 | 1,527 |
| Inheritance | 302 | 321 | 832,222 | 137 |
| Interfaces | 316 | 468 | 834,082 | 156 |
| Composition | 288 | 306 | 5,427,340 | 1,693 |

The two JIT CPU runs measured 1.878 and 1.890 s. The two interpreter CPU runs measured 2.226 and 2.416 s. The checks use shared Rust logic and performed identical counted work. These timings on one Mac do not establish an engine-specific cause for the difference.

The five rows account for about 96% of validation CPU. The [full per-launch table](phases.csv) also covers the other checks, including origin metadata, variance, signature uniqueness, fields, properties, attributes and entry selection. The three `inh_` rows break down inheritance and are already included in that row. The remainder includes building and dropping the scoped lookup index, destruction of local validation state and boundary reporting.

## Work to eliminate

The first latency experiment selected from this profile was the [abstract-method scan](#using-the-owner-index-for-abstract-methods). Its subphase cost 205 ms on JIT and 211 ms on interpreter, and the existing index reproduced the exact candidate order after filtering. For allocation traffic, start with composition inspection. The resolver offers a larger opportunity but has more substitution and error-ordering obligations.

1. **Inspect composition operands directly.** The validator cloned and mapped a method 11,562 times to discover whether it contained a compound type. 10,808 inspections found none. Reading the same operands while excluding generic bounds gave the same decision for every inspection on both engines. That discovery step alone requested 396.9 MiB. A further 17,692 fallback checks cloned the enclosing method and replaced its body to inspect just one instruction, requesting 1,179.7 MiB. Start with the full-method scan because its decision has a direct comparison. Keep visiting after a match so an invalid dependent shape still fails in order. For the single-instruction path, preserve the dependent signature and boxed argument operands that survive the current transformation. The inherited-context check has different coverage and includes bounds. [Earlier operand-coverage analysis](../../managed-startup/dynamic-access/README.md#why-structural-composition-needs-its-own-experiment)
2. **Use the existing owner index to avoid whole-table scans.** The concrete-class abstract-slot check visited 36,313,200 candidate method rows. Owner lookup supplied 20,173. Across 3,300 scans the audit compared the exact filtered method row sequence and order with the full scan. The inherited interface contract check agreed in all 215 comparisons (2,365,860 candidate rows versus 831). Keep the original abstract, helper, ownership and contract predicates and the existing fallback outside an indexed scope. The audit measured candidate elimination. The CPU timing of a replacement remains to be measured.
3. **Avoid rebuilding callees just to check access.** Method-body validation made 64,439 successful general resolver calls. Access validation made 51,234, for 10,499 distinct structural method references, all of which also occurred during the body checks. The resolver alone requested 2,376 MiB in the former and 1,525 MiB in the latter. An access check reads the resolved owner, parameters and return. Test a borrowed effective declaration for eligible calls and retain authoritative resolution for substitutions and adapters that can fail. Each caller still needs its own visibility check in its declaring scope. Identical target keys alone do not authorize reuse of an access decision. [Per-phase resolution counts](audit.csv)

The comparisons cover this valid Shipping load set. Before adopting a replacement, compare ordered errors on bound-only compositions, malformed dependent signatures, failing substitutions, inaccessible members and ambiguous inherited contracts. Recheck the time to the first test independently of allocator traffic.

## Measurement

Six serial, fresh macOS ARM64 processes ran the prebuilt worker with Shipping as their working directory. During preliminary profiling a concurrent build changed the DLL. We discarded those measurements and froze the worker, private dependency and manifest in a separate directory for all six phase runs and both audit runs. Worker SHA-256 was `81f589fcdafe3e12768a00cc1f3b5bf064b861b68763d5e6c44b4abfb8b3f2e7`, private Neo.Testing SHA-256 was `19a210df45eecbc444b9431bac5303e638785e94c44ff5710f60f8a87a429f38` and the dependency manifest SHA-256 was `bdb2c1d7c225cf18b46b0bfb87e87e1902b0cce8b3893f9245e8d0cf79aa92a7`. The source baseline was `993ce6ca4`. Two CPU-only launches per engine ran in opposite orders around one allocation-counted launch per engine. The table shows mean process CPU between check boundaries with counting disabled. The allocation runs produced identical counts and requested bytes for every check on both engines. Allocation and zeroed allocation count their requested size; reallocation counts one call and the new requested size. Every launch passed the 23 in-process POSTs in `shipping.forms`. These measurements stop at the return from linked validation; they exclude source reference checking in the surrounding linker, JIT typed verification, compilation and test execution.

To reproduce, apply [the phase probes](phases.patch) to the baseline with `git apply --unidiff-zero`, then build both executables with `cargo build --locked --release -p neoclr -p neoclr-codegen --bins`. Put them in a private copy of the same SDK. Run the prebuilt worker using the [direct host command](../README.md#prebuilt-worker-control) with the selected engine. Set `COUNT_CHECK_ALLOCS=1` for the separate allocation run. For the reuse audit apply [the additional audit probes](reuse-audit.patch), rebuild, and set both `CHECK_AUDIT=1` and `COUNT_CHECK_ALLOCS=1`. Its instrumentation adds work, so use the phase-only binary for timing.


## Using the owner index for abstract methods

For every concrete type, the validator traverses its lineage in derived-first order. At each owner it reads the existing method index in module row order and applies the same abstract flag and resolved-owner test. It substitutes the lineage owner's generic arguments and dispatches each qualifying contract as before. Outside an indexed scope the same iterator falls back to the full method table. The [interface contract comparison](#using-the-owner-index-for-inherited-interface-contracts) follows below.

Two competing invalid declarations exercise diagnostic precedence. A concrete child of a generic abstract base also declares an interface without implementing its member. Both host binaries reject the missing abstract slot first. Implementing that slot exposes the same missing-interface diagnostic on both binaries. The [owner-index test](../../../../src/runtime_lookup.rs) compares index ordering with a linear reference and the [inheritance tests](../../../../tests/abstract_classes.rs) cover dispatch and the competing diagnostics.

| Engine and policy | Abstract methods CPU, ms | Linked validation CPU, ms | First test elapsed, s | First test CPU, s |
| --- | ---: | ---: | ---: | ---: |
| JIT, linear | 204.563 | 2019.904 | 5.490 | 4.973 |
| JIT, indexed | 2.108 | 1947.791 | 5.290 | 4.923 |
| Interpreter, linear | 205.416 | 1859.285 | 3.947 | 3.869 |
| Interpreter, indexed | 3.628 | 1872.144 | 4.413 | 4.183 |

The abstract-method loop saved about 202 ms of CPU on both engines. Mean launch-to-test elapsed fell by 0.20 s on JIT and rose by 0.47 s on interpreter. Work outside the loop accounted for the difference. With two observations per configuration on a shared machine, whole-worker startup remains inconclusive.

Each value is the mean of two fresh processes per engine and policy. The [eight individual runs](owner-startup.csv) used the frozen worker and dependencies fingerprinted above. All passed the same 23 in-process POSTs on macOS ARM64. Separate optimized host and codegen binaries were built from `0cd85eb17` and the owner-index change with matching probes. The probes timed the abstract-method loop and linked validation with the process CPU clock. Startup elapsed runs from host launch to the first VM instruction dispatched in the selected test. Startup CPU includes the JIT launcher through child spawn plus the executing process through test dispatch. The suite duration covers work after startup. Run order reversed in the second round.


## Using the owner index for inherited interface contracts

The validator walks each substituted interface in the same inheritance order. It reads the method candidates for the resolved owner in module row order, then applies the existing helper, explicit-implementation and ownership predicates. Signature substitution and comparison still run on every surviving contract. The [original audit](#work-to-eliminate) compared the filtered row sequences on this worker for all 215 interface views. They matched exactly across 2,365,860 linear candidates and 831 indexed candidates.

A [competing-error regression](../../../../tests/interface_inheritance.rs) gives a child two incompatible inherited methods and repeats one generic parent. Both hosts return the incompatible-contract error first. Making the return types agree exposes the duplicate-interface error in both hosts. The CLI comparison checked stdout, diagnostic text and exit status.

| Engine and policy | Inherited contract checks CPU, ms | Linked validation CPU, ms | First test elapsed, s | First test CPU, s |
| --- | ---: | ---: | ---: | ---: |
| JIT, linear | 318.310 | 1825.593 | 5.604 | 4.829 |
| JIT, indexed | 1.247 | 1468.889 | 4.731 | 4.437 |
| Interpreter, linear | 292.039 | 1723.595 | 3.994 | 3.813 |
| Interpreter, indexed | 1.249 | 1469.397 | 3.681 | 3.567 |

The check saved 317 ms of CPU on JIT and 291 ms on interpreter. Mean time to first test fell by 0.87 s and 0.31 s respectively. The JIT wall-time difference exceeds the measured check saving, and two runs per policy on a shared Mac are insufficient to attribute that entire difference to the index.

Two rounds used eight serial fresh processes in opposite orders on macOS ARM64. Each completed the 23 POSTs in `shipping.forms`. The control used `3fe3dcba6`; the candidate added the owner-index lookup. Both optimized binaries had identical instrumentation. They used the SDK libraries and fingerprinted private worker directory from the abstract-method comparison. Each engine recorded 215 contract-check intervals per run, including owner resolution, filtering, substitution and conflict checks. The table sums those intervals and reports mean CPU separately from elapsed time to first test dispatch. [Individual launches](interface-owner-startup.csv)

## Borrowing method operands for composition validation

The composition validator now reads the operands of each method directly to decide whether it needs compound-storage checks. It uses the same operand definitions and order as the type mapper. Method bounds are excluded from this decision because they constrain which instantiations are valid. The inherited-context check still considers bounds when it validates a substituted body.

A regression compares the borrowed operand sequence, including type-token flags, with the old mapping of a method with its bounds removed. Another test combines a malformed dependent signature with an unsupported compound argument address. Both host binaries reported the malformed signature first and the address error after the signature was corrected. They also assembled the valid fixture to byte-identical module output.

| Engine and scan | Composition CPU, ms | Linked validation CPU, ms | First test elapsed, s | First test CPU, s |
| --- | ---: | ---: | ---: | ---: |
| JIT, mapped copy | 289.529 | 1441.213 | 4.898 | 4.432 |
| JIT, borrowed | 222.489 | 1380.434 | 4.722 | 4.304 |
| Interpreter, mapped copy | 282.981 | 1447.172 | 3.440 | 3.403 |
| Interpreter, borrowed | 223.245 | 1418.474 | 3.584 | 3.474 |

Across the entire composition check, both engines went from 5,427,340 allocation calls and 1,775,225,176 requested bytes to 4,267,870 calls and 1,359,003,816 bytes. The difference of 396.9 MiB matches the earlier audit of the full-method scan. These are cumulative Rust allocator requests on the validating thread. The single-instruction fallback still constructs temporary methods.

The composition check saved 67 ms of CPU on JIT and 60 ms on interpreter. Mean launch-to-test elapsed fell by 0.18 s on JIT and rose by 0.14 s on interpreter. The startup samples overlap within each engine, so a consistent end-to-end gain has yet to be established.

The control was `2f51e2322`. Both release builds used matching probes, SDK libraries and the frozen worker fingerprinted above (1,876 types and 11,004 methods). Timing used two serial rounds in opposite order on macOS ARM64. Four separate launches counted allocations. Each of the twelve launches passed all 23 in-process POSTs in `shipping.forms`. Startup ends at the first instruction of the selected test and includes launcher CPU through child spawn on JIT. [Individual launches](composition-startup.csv)

## Checking a single instruction without copying the method

After the full-method scan finds a compound type, the validator applies instruction-specific storage rules. The fallback used to copy the enclosing method, clear its ordinary signature and body, attach a copy of the current instruction and map the temporary method. The earlier Shipping audit counted 17,692 such checks. The fallback now borrows the dependent function type and boxed-argument type, checks the function shape, then visits the instruction through the same operand traversal used by method mapping. The old synthetic return type was always `Void` and contains no compound.

The ordering matters even for an instruction with no type operand. A compound in either retained context causes the fallback to reject the current `ldc.i4`. Removing those contexts exposes a later unsupported `sizeof`. A malformed no-result function shape is rejected by the enclosing scan before either instruction error.

| Engine and fallback | Composition CPU, ms | Linked validation CPU, ms | First test elapsed, s | First test CPU, s |
| --- | ---: | ---: | ---: | ---: |
| JIT, copied | 227.615 | 1378.807 | 4.638 | 4.358 |
| JIT, borrowed | 72.186 | 1268.112 | 4.628 | 4.197 |
| Interpreter, copied | 246.905 | 1437.540 | 3.959 | 3.619 |
| Interpreter, borrowed | 74.607 | 1218.448 | 3.252 | 3.207 |

Both engines recorded 4,267,870 → 595,982 allocation calls and 1,359,003,816 → 121,967,578 cumulative requested bytes during composition validation. Borrowing eliminated 3,671,888 calls and 1,179.7 MiB per launch. The counters cover Rust allocations on the validating thread.

The control was `b4c73751c`, which already borrowed the full-method scan. Both optimized builds used matching probes, identical SDK dependencies and the fingerprinted frozen worker above. Two serial timing rounds ran in opposite order on macOS ARM64. Four separate launches measured allocations. Each launch passed all 23 POSTs in `shipping.forms` and validated 1,876 types and 11,004 methods. Startup ends at the first instruction of the selected test. The JIT CPU measurement includes the launcher through child spawn. [Individual launches](instruction-startup.csv)

Both timing pairs on each engine used less validation CPU with borrowing. Mean time to first test changed by 0.01 s on JIT, with opposite wall-time changes in its two pairs. The interpreter reached the test sooner in both pairs, by 0.24 s and 1.18 s. The spread limits the precision of the observed startup saving.

## Checking substituted methods in the caller's context

When a compound method calls a generic helper, the resolver substitutes the callee and places it on the validation worklist with the caller’s generic context. The inherited-context check previously copied that method, checked each type, and discarded the result. It now uses the existing full borrowed traversal, which visits generic bounds before instruction operands. The earlier substitution step still produces the method that validation consumes.

The regression uses a caller with one generic parameter and a callee with three. It puts two out-of-scope caller indices in the substituted method, one in an interface bound and one in a type-token instruction. The bound error appears first. Correcting the bound exposes the instruction error. An invalid parameter index in the callee definition still fails during substitution, before either inherited-context diagnostic.

| Engine and inherited-context check | Composition CPU, ms | Linked validation CPU, ms | First test elapsed, s | First test CPU, s |
| --- | ---: | ---: | ---: | ---: |
| JIT, copied | 78.969 | 1296.363 | 4.994 | 4.499 |
| JIT, borrowed | 71.927 | 1354.686 | 4.951 | 4.396 |
| Interpreter, copied | 79.209 | 1376.035 | 3.743 | 3.600 |
| Interpreter, borrowed | 72.329 | 1224.510 | 3.368 | 3.307 |

Both engines recorded 595,982 → 547,763 allocation calls and 121,967,578 → 111,850,517 cumulative requested bytes during composition validation. Borrowing eliminated 48,219 calls and 9.6 MiB per launch. The counters cover Rust allocations on the validating thread.

The control was `f7c77d561`, which already borrowed the full-method and single-instruction scans. Both optimized builds used matching probes, identical SDK dependencies and the fingerprinted frozen worker above. Two serial timing rounds ran in opposite order on macOS ARM64. Four separate launches measured allocations. Each launch passed all 23 POSTs in `shipping.forms` and validated 1,876 types and 11,004 methods. Startup ends at the first instruction of the selected test. The JIT CPU measurement includes the launcher through child spawn. [Individual launches](context-startup.csv)

Mean composition CPU fell by about 7 ms on each engine. JIT startup elapsed moved in opposite directions across the two pairs. The interpreter reached the test sooner in both pairs, but its mean 0.37 s difference exceeds the measured reduction in composition CPU. These runs establish the allocation saving and leave the size of any end-to-end startup benefit uncertain.

## Profiling method resolution by caller

The [resolver profile](resolution.md) separates instruction validation, signature access and the second lookup for constructors. It compares eligible borrowed declarations and owned fallbacks with the production resolver on the frozen Shipping worker.
