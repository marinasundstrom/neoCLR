# Borrowing function operands during validation

The original-scope linker checks whether each type is accessible from the caller and whether each source module declares the references it uses. Both checks called `Function::map_types` with a callback that checked a type and returned a clone of it. The mapper cloned the entire function, including its body, rewrote its operands and returned a function that both validators discarded. The [preceding profile](../combined-link/README.md) measured 3.65 GiB of cumulative Rust allocation requests in preparation for empty managed entry.

## Inspection, transformation and materialization

| Operation | Example in this experiment | Information required |
|---|---|---|
| Inspection | Checking an operand's visibility or its module reference | Borrow the operand and check it in the current caller and load set. The result is success or the first diagnostic. |
| Transformation | Substituting concrete type arguments or binding scoped names | Produce the changed types or function, preserving the original source where needed. |
| Materialization | Building a callable JIT entry or generated native code for a selected body | Construct and own the representation needed for execution, with the appropriate lifetime. |

The experiment moves only the function-operand walk in the two validators onto the inspection path. Property handling, type resolution, verification policy and JIT materialization follow their existing paths. All metadata is decoded on each launch. Both policies use one executable and the same original-scope verification.

One ordered definition describes the function operands for both the mutable mapper and the borrowed visitor. The same definition covers constraint bounds, explicit implementations, instruction operands, type-token flags and the order of imported return, owner, parameter and generic argument types. Each call propagates its first error. After checking the signature operands and before the constraints, both paths validate the dependent function shape. The rewriting path also copies its materialized fields at that point. The borrowed path needs only its validation result. Instructions outside the original mapper's type-operand set remain a shared no-op case; adding a new type-bearing opcode still requires updating that one definition.

## Finding

Read-only validation is justified at these two sites. On empty entry, visiting removed 352,490 allocation calls and 116.51 MiB of cumulative requests across the two phases. This removes 12.6% of the bytes requested by the two validators. They still requested 811.2 MiB on empty entry, which includes the checks and resolution they perform on borrowed operands. Median phase CPU fell on both JITs. On HTTP the same change saved 1,088,966 calls and 344.85 MiB, and phase CPU improved in seven of eight pairs. The measurements support using a borrowed interface when the caller inspects data. They do not measure a general benefit from redesigning metadata or delaying executable materialization.

## Measurements

Median of four fresh processes per cell. CPU is the sum of the two validation phases in each process. The pair count gives the number of rounds in which the visitor used less validation CPU. The same number of functions was inspected in both modes.

| Application | JIT | Validation CPU, clone → visit (ms) | Pairs favoring visit | Clones removed | Allocation calls removed | Requested MiB saved |
|---|---|---:|---:|---:|---:|---:|
| entry | eager | 259.6 → 233.4 | 4/4 | 8,486 | 352,490 | 116.51 |
| entry | lazy | 262.0 → 246.5 | 3/4 | 8,486 | 352,490 | 116.51 |
| reflection | eager | 260.0 → 238.2 | 3/4 | 8,490 | 352,680 | 116.57 |
| reflection | lazy | 282.5 → 228.5 | 4/4 | 8,490 | 352,680 | 116.57 |
| http | eager | 1,183.5 → 1,133.0 | 4/4 | 18,554 | 1,088,966 | 344.85 |
| http | lazy | 1,321.2 → 1,151.4 | 3/4 | 18,554 | 1,088,966 | 344.85 |

### Individual validation phases

| Application | JIT | Phase | CPU ms, clone → visit | Calls, clone → visit | Requested MiB, clone → visit | Sampled peak RSS MiB, clone → visit |
|---|---|---|---:|---:|---:|---:|
| entry | eager | access | 94.3 → 84.0 | 1,214,078 → 1,033,079 | 460.2 → 401.7 | 246.0 → 245.8 |
| entry | eager | references | 165.3 → 148.2 | 1,283,827 → 1,112,336 | 467.5 → 409.4 | 310.0 → 310.0 |
| entry | lazy | access | 97.7 → 85.5 | 1,214,078 → 1,033,079 | 460.2 → 401.7 | 245.7 → 245.6 |
| entry | lazy | references | 164.0 → 160.0 | 1,283,827 → 1,112,336 | 467.5 → 409.4 | 310.4 → 309.7 |
| reflection | eager | access | 97.8 → 85.6 | 1,214,911 → 1,033,815 | 460.3 → 401.8 | 246.0 → 245.9 |
| reflection | eager | references | 157.0 → 152.6 | 1,284,721 → 1,113,137 | 467.6 → 409.5 | 310.1 → 310.0 |
| reflection | lazy | access | 99.6 → 82.6 | 1,214,911 → 1,033,815 | 460.3 → 401.8 | 245.7 → 246.1 |
| reflection | lazy | references | 184.4 → 145.8 | 1,284,721 → 1,113,137 | 467.6 → 409.5 | 309.4 → 310.0 |
| http | eager | access | 366.9 → 345.0 | 4,279,000 → 3,724,674 | 1,518.4 → 1,345.6 | 606.4 → 518.2 |
| http | eager | references | 820.5 → 788.0 | 4,531,640 → 3,997,000 | 1,539.3 → 1,367.3 | 528.3 → 506.2 |
| http | lazy | access | 400.9 → 343.0 | 4,279,000 → 3,724,674 | 1,518.4 → 1,345.6 | 405.7 → 589.9 |
| http | lazy | references | 920.3 → 815.4 | 4,531,640 → 3,997,000 | 1,539.3 → 1,367.3 | 503.7 → 488.8 |

### Process measurements

| Application | JIT | CPU to managed entry ms, clone → visit | Elapsed to managed entry ms, clone → visit | Process peak RSS MiB, clone → visit |
|---|---|---:|---:|---:|
| entry | eager | 1,421.7 → 1,396.8 | 1,447.5 → 1,421.2 | 484.3 → 483.7 |
| entry | lazy | 1,428.3 → 1,452.7 | 1,447.3 → 1,486.9 | 484.4 → 484.8 |
| reflection | eager | 1,611.3 → 1,572.3 | 1,629.6 → 1,591.2 | 489.1 → 491.1 |
| reflection | lazy | 1,702.5 → 1,567.0 | 1,961.8 → 1,587.6 | 483.8 → 488.7 |
| http | eager | — | — | 640.5 → 631.5 |
| http | lazy | — | — | 625.6 → 630.4 |

The empty-entry and reflection peaks cover the full process. HTTP timing trials truncate at the common verifier boundary. Process CPU to entry moved in opposite directions between JITs on empty entry. RSS variation was much larger than the typical difference between policies. The reproducible improvement is allocation traffic in the two validators. Neither cumulative requested bytes nor sampled RSS measures retained function memory. [Individual trials](trials.jsonl) · [Executable and input fingerprints](inputs.json)

## Correctness evidence

* Across 24 native images, a test-only copy of the pre-experiment mapper and the visitor observed the same 156,700 operands in the same order across 9,353 functions, including 261 descriptive type-token visits. Both see a constructed generic type as one operand; the existing context-sensitive check continues to examine its nested arguments.
* Each policy passed 16 focused tests covering nested generic signatures, inaccessible types, invalid direct references, token flags, callback order and signature failures. The missing-reference and visibility cases produced byte-identical debug representations of the fault, including code, message, function, instruction and stack trace. A callback failure on an earlier operand also took precedence over the invalid function-shape error.
* Separate untimed runs compared the complete bound module bytes for each application under both policies on both JITs. For empty entry and reflection, the final selected NEOX module and JSON report matched byte for byte and reproduced the hashes recorded before the traversal change. Both apps returned their expected output. [Previous output hashes](../framework-receipt/results.json)
* The HTTP benchmark served HTTP 200 and `Hello, Ada!` on loopback with the lazy visitor and eager cloning validator. Their bound modules, complete selected modules (streamed as JSON), and selection reports matched byte for byte. This separate run checked behavior and output. [HTTP artifact hashes](http-smoke.json)

## Other candidates observed in the source

* The access and reference checks also clone a property before walking its types. The function experiment excludes those copies. Count property visits and their size before extending the interface. [Access checks](../../../../src/access.rs) · [Reference checks](../../../../src/references.rs)
* Linked function-signature validation calls the same mapper to check function-return constraints, then discards the mapped function. This is the closest additional inspection case. It needs its own diagnostic-order and allocation comparison. [Linked validation](../../../../src/vm.rs)
* Call stack-effect analysis resolves a method to read its no-result flag. The resolver can materialize a substituted function, including its body. A signature-only result is worth measuring, provided it still checks overload identity, constraints and interop lowering. This case has different semantics from a read-only operand walk. [Stack effects](../../../../src/verifier.rs) · [Resolution](../../../../src/vm.rs)

## How to reproduce

Use the macOS ARM64 SDK and the managed [startup benchmark inputs](../README.md). In a disposable checkout of `ebea1224d`, apply the existing combined-link phase probe, then the traversal experiment. The default experiment mode uses the cloning validator. `READ_ONLY=1` selects the borrowed visitor.

```sh
git apply --unidiff-zero /path/to/combined-link/probe.patch
git apply --unidiff-zero /path/to/read-only-validation/prototype.patch
cargo build --release -p neoclr-codegen
```

Pass `--out`, `--sdk`, `--host`, `--codegen` and an unused `--results` path to `measure.py` with `--cases entry reflection http --repeats 4`. It appends trials as they finish. In each case, one warm-up per engine and policy precedes four fresh-process rounds with reversed engine and policy order. HTTP phase trials stop immediately after original-program verification, before selection or native code generation. Empty entry and reflection run to completion. The HTTP probe uses the real benchmark application, module set, object root, host options and reflection policy. The separate `http-smoke.py` command accepts the same paths and drives the listener over loopback.

`trials.jsonl` records each validation phase as **process CPU nanoseconds, Rust allocation calls, cumulative requested bytes, functions visited, function clones at the two validation call sites, and sampled peak resident bytes**. Allocation totals include the requested new size of reallocations. RSS is sampled outside the process via macOS proc_pidinfo at roughly 2 ms intervals for the first 20 s, then roughly 20 ms. The interval maximum can miss short spikes and includes memory owned by the rest of the process. Process peak RSS comes from wait4. Artifact dumps and output comparisons run separately from timing.

For the focused regressions, run the following in the patched checkout. The operand audit extracts the original mapper from Git into a test-only method. It compares each callback's type and token flag in order for every function in the supplied images.

```sh
for mode in 0 1; do
  READ_ONLY=$mode cargo test --release -p neoclr --test read_only_validation --test references --test type_visibility
  READ_ONLY=$mode cargo test --release -p neoclr --lib traversal_regression
done
python3 /path/to/read-only-validation/oracle.py . --sdk "$SDK" --out "$CASES"
```
