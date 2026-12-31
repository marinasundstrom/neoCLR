# What does it cost to inspect one loaded source?

The original loader joins and normalizes its executable metadata, binds members, then normalizes each original source again to validate that source’s declared references. Those two representations can differ. The executable image has resolved member identities and drops primitive-reference declarations. The reference validator must still consider the original source’s manifest, attributes, symbolic calls and definition order. Substituting executable rows wholesale could change binding or suppress an error.

The prototype borrows an original function row when normalizing it would produce the identical row. It uses the same operand visitor as rewriting. It admits simple and nested identities within the existing depth bound. Scoped names, compositions, tuple and function shapes, return projections, contextual array names, function-signature materialization and custom attributes conservatively use the existing normalizer. Type declarations, assembly metadata and module attributes use the same normalization as the control. A temporary list keeps borrowed and owned methods in their original order. Both paths finish normalizing the source before validating any of its reference uses.

Scopes, array backing selection and composition validation depend on the linked type context. Manifest membership, access, overload choice and generic substitutions depend on the current load set. The prototype rechecks them. No source receipt, persistent index, binary fingerprint check or previous successful validation is consulted. The benchmark hashes inputs externally to identify the run. The same binary hosts both configurations.

## Startup and phase timings

| Fresh process, median (s) | Control | Borrowed |
| --- | ---: | ---: |
| First application log | 3.657 | 3.559 |
| Listener ready | 4.656 | 4.557 |
| First verified response | 4.916 | 4.814 |

Three serial pairs ran in alternating order after the regression suites and diagnostics finished, using the same executable and managed input fingerprints. The initial qualification series overlapped a local test build and is recorded separately. Each first response includes the loopback connection, status check and complete expected body.

| Process CPU per launch (ms), median | Control | Borrowed |
| --- | ---: | ---: |
| Preparation of normalization context | 6.27 | 5.67 |
| Source snapshot clone | 30.07 | 1.42 |
| Normalize assembly and type rows | 1.32 | 0.72 |
| Process method rows (including necessary clones) | 48.58 | 17.54 |
| Reference resolution and validation | 741.06 | 736.73 |
| Drop source representation | 13.47 | 2.85 |
| Sum of phases per run | 841.44 | 764.72 |
| Whole original-scope load | 2,544.13 | 2,462.02 |

Per-phase and total medians are taken independently. Borrowing removes substantial allocation traffic. The first log still takes several seconds. The source copy is one component of original-scope validation.

## What borrowing eliminates

Across 22 input sources, 8,581 of 9,282 method rows (92.4%) matched the authoritative normalized representation in the audit. System.Runtime contributed 4,034 borrowed rows out of 4,206. The control clones all 9,282 methods in the source snapshot, then clones them again in the mapper. The prototype copies 701 methods in the mapper and copies none in the header. Each source’s temporary storage is released before the next source.

| Memory, separate allocation runs | Control | Borrowed |
| --- | ---: | ---: |
| Source snapshot clone, cumulative requests | 168.47 MiB | 6.00 MiB |
| Method-row processing, including mapper clones | 185.21 MiB | 34.41 MiB |
| Reference resolution and validation | 1,468.72 MiB | 1,468.72 MiB |
| Largest single source representation held at validation | 61.73 MiB | 10.10 MiB |
| System.Runtime representation held at validation | 61.73 MiB | 5.81 MiB |
| Whole original-scope allocation calls | 24,915,044 | 24,135,808 |

The prototype eliminated 328,486,180 requested bytes (313.27 MiB) across original-scope loading. Allocation counts and request sizes for reference checks remained identical. In the separate clone diagnostic, copying methods inside the mapper accounted for 23.71 ms CPU and 151.42 MiB on the control, versus 3.84 ms and 20.46 MiB with borrowing. These figures are included in method-row processing. The remaining work there includes traversing operands and constructing any required normalized values.

The detailed reference probes found 223,224 named-type lookups, with zero allocations and 131–133 ms CPU across configurations, and 46,279 method resolutions with 3,988,964 allocations, 1,366.49 MiB and 548–564 ms CPU. Method resolution alone accounts for 93.0% of the requested bytes inside reference validation. The resolver timers include candidate selection, substitution and any discarded implementation. Their overhead raises the enclosing phase time, so use the paired low-overhead phase measurements to judge startup.

## Which validations still run?

The HTTP edit fixtures add a constructor call, change a literal, select a different generic callee, shift combined indices and alter dependency metadata. The loader still enumerates construction sites in unused code. The separate cross-assembly constructor fixture gains a new initialization failure when an unused caller starts constructing the framework value. Tests also cover denied visibility, explicit member identities, attributes, legacy manifests and indirect references. The targeted ordering regression places an unresolved call in the first method and an invalid scoped type in a later method. In both paths the later normalization fault wins, as it does in the ordinary loader.

## Measurement boundaries

The wall clock and process CPU cover six adjacent operations per source. Ancestry prepares the normalization context. Clone copies the source into owned storage (only the header and declarations for the borrowed path). Header binds the type and assembly operands. Functions traverses, clones and normalizes method rows as required. References includes the source-scoped lookup index, attributes, types, calls, access checks and teardown. Release drops the owned rows and header. The probes exclude the caller’s earlier whole-image normalization, structural validation and later typed verification. Application milestones include those costs.

Separate allocator runs count requested bytes and allocation calls and subtract frees using the old layout on realloc. Net requested bytes at the release boundary measure the extra source representation held for validation. This is a live allocation-size measurement; it excludes shared input storage, spare pages held by the allocator, and any transient peak inside the phase. The inputs outlive the borrowed view. Detailed probes inside reference validation time named-type and method resolution independently. A nested clone probe times the method copy inside the authoritative operand mapper. These per-operation timers add overhead. Use the untimed-per-operation runs for phase comparisons.

## Next experiment

Start with `references::check_call`. Its ordinary consumer needs the resolved declaring module; structural function contracts also need the effective owner type. The current source-aware resolver returns an owned function and can substitute and validate its entire body before that consumer discards it. It also checks for source-local internal calls when no definition ID is present. First separate that candidate search from the time and allocations for body materialization. Prototype a borrowed declaration identity for an already-bound ordinary call, using the authoritative candidate selection and visibility rules. Keep the full resolver for any case where processing the body or a function adapter can still produce an earlier error. Compare each selected identity and first diagnostic against full resolution before broadening coverage. The inclusive resolver measurement is a ceiling for this experiment.

## Reproduction

Build the macOS ARM64 release codegen with the existing experimental feature and supply the [frozen conditional HTTP suite](../forwarding-descriptors/executing-entry.md), its SDK and matching JIT host. Python requires cbor2. Run from this directory with a fresh work directory.

```sh
cargo build --release -p neoclr-codegen --features experimental-framework-facts
python3 profile.py --work "$NEW_WORK" --out "$HTTP_SUITE" --sdk "$SDK" \
    --codegen "$EXPERIMENTAL_CODEGEN" --host "$JIT_HOST"
SOURCE_ROWS_TIMING_ONLY=1 python3 profile.py --work "$TIMING_WORK" --out "$HTTP_SUITE" \
    --sdk "$SDK" --codegen "$EXPERIMENTAL_CODEGEN" --host "$JIT_HOST"
python3 summarize.py --work "$NEW_WORK" --timing-work "$TIMING_WORK" --output results.json
```

The driver runs the control and prototype serially on loopback in alternating order. Audit mode independently materializes and compares the serialized contents of every borrowed row. Allocation and resolver timing use separate launches. For every input, the driver checks the ordered typed-verification digest, ordered native publications, constructor census, first diagnostic and expected responses on both branching paths and the edited endpoint. The report packager also checks outcomes against the previous experiment’s direct verifier. The data retains individual measurements and fingerprints. [Results](results.json)
