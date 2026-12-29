# Generic specialization on the shipping app

Dependency discovery took **154.96 of 170.15 seconds (91.1%)** across the two expansions. Building receiver sets for dispatch contracts took 68.28 s and testing conformance took 68.47 s. Those two operations accounted for 80.4% of the full specialization time.

| Exclusive elapsed time | Initial roots (s) | With task-queue root (s) | Total (s) | Share |
| --- | ---: | ---: | ---: | ---: |
| Body rewriting | 0.332 | 0.373 | 0.705 | 0.41% |
| Type substitution | 5.320 | 5.402 | 10.722 | 6.30% |
| Constraint checks | 0.306 | 0.306 | 0.612 | 0.36% |
| Dependency discovery | 76.559 | 78.399 | 154.958 | 91.07% |
| Type lowering | 0.469 | 0.616 | 1.085 | 0.64% |
| Worklist and method-row installation | 0.294 | 0.381 | 0.675 | 0.40% |
| Final metadata and report | 0.234 | 0.846 | 1.079 | 0.63% |
| Setup and cleanup | 0.103 | 0.210 | 0.313 | 0.18% |
| **All phases** | **83.617** | **86.534** | **170.151** | **100%** |

## Where discovery spends its time

| Part of dependency discovery | Both passes (s) | Share of full specialization |
| --- | ---: | ---: |
| Receiver set construction | 68.283 | 40.13% |
| Interface and class conformance | 68.469 | 40.24% |
| Remaining dispatch work | 12.805 | 7.53% |
| Initializer discovery | 3.042 | 1.79% |
| Body and contract inventory | 1.900 | 1.12% |
| Method and inherited target resolution | 0.460 | 0.27% |

For each dispatch contract, the specializer starts with the constructed receivers. For contracts other than Object display, it walks the current shapes, constructs closed receiver types and deduplicates them against the growing list. It then tests candidate receiver/contract pairs for conformance. The receiver-set timer covers cloning, walking, constructing and deduplicating together. The conformance timer covers `selection::implements_interface`, including assignability or inheritance traversal, with nested substitution and constraint work charged separately. [Specialization loop](../../../runtime/codegen/src/specialization.rs) · [Conformance check](../../../runtime/codegen/src/selection.rs)

The first optimization to test is reusing the ordered receiver set while its inputs are stable. Processing a dispatch target can discover additional shapes. A comparison should exercise those additions and verify identical expanded method rows, dispatch targets and reflection metadata. Count repeated ordered receiver sets and repeated closed receiver/target pairs within an expansion before deciding which results to cache. This profile measures the cost of the checks. The [receiver reuse measurement](receiver-reuse.md) counts exact repeats within and across those passes.

## What was measured

Two private release binaries at `0d438a3ea` ran the same shipping assembly, host, reflection roots and local PostgreSQL database on an Apple M1. Both used lazy JIT. The timed function, `expand_tracking_methods`, runs in the shared linker before eager and lazy compilation diverge. One binary measured only pass boundaries. The other kept a thread-local monotonic clock and changed its active category on entering and leaving measured scopes. Nested calls suspend the caller’s category. All exclusive intervals sum exactly to the detailed pass time in nanoseconds. These are elapsed times on the specialization thread and include time it was descheduled.

- **Body rewriting** covers `Specializer::function`, including cloning the method, rewriting its signature and instructions, and borrowed-call lowering. Nested resolution, type lowering, substitution and constraints have separate totals.
- **Substitution** covers the common structural substitution routine for owner, method and Self parameters, including calls from dispatch and constraint checks.
- **Constraints** covers the specializer's method-bound checks, constructed-type arity, argument and bound validation, and runtime generic check entry points. Nested substitutions accrue to substitution.
- **Dependency discovery** sums the six scopes in the second table. Dispatch conformance is a distinct operation from validating a generic parameter bound.
- **Remaining time** covers executable type lowering, pending-worklist bookkeeping and installation of rewritten methods, final type metadata/report generation, setup and cleanup. The probe does not separately attribute allocations or measure selection after specialization.

The control passes took 82.001 s and 83.111 s (165.112 s combined). The detailed runs totaled 170.151 s. Both processes ran concurrently on a shared machine, so the difference also includes scheduling and host load. Each processed 11,392 and 11,395 methods. Each served the English home page and returned the expected 120.00 PostgreSQL quote for a 2.5 kg parcel to Sweden. The linked module and full report matched the prior shipping result byte for byte. [Raw timings, category membership and output hashes](specialization-phases.json)

## Reproducing the probe

Apply the [pass-boundary and output probe](specialization-control.patch) to a private checkout at the measured revision using `git apply --unidiff-zero`. Build `cargo build --release -p neoclr-codegen` and save the binary. Apply the [exclusive timing probe](specialization-phases.patch) on top, rebuild, and save the second binary. Launch the same shipping workload on separate private ports with each binary, `NEOCLR_JIT_LAZY=1`, and distinct `SPEC_OUTPUT` paths. Compare the output files and collect the `SPEC_PASS` and `SPEC_EXCLUSIVE` stderr lines. [Shipping setup](../../../samples/web/shipping/README.md)
