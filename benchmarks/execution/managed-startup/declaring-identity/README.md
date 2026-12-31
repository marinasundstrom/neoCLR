# Resolving the declaring identity of a method reference

For an ordinary call, the direct-reference check needs the producer module. The result of resolution retains the complete member identity (module, revision and row). A structural function member has an effective function-owner type whose constituent types must be checked instead. The experimental resolver returns one of those two results and can borrow the ordinary identity from the linked definition.

## Frozen HTTP result

| Reference-validation measurement | Full | Identity projection |
| --- | ---: | ---: |
| Mapper function clones during reference checks | 74,417 | 24,165 |
| Method-resolution allocation calls | 3,988,964 | 1,694,981 |
| Method-resolution requested bytes (MiB) | 1,366.49 | 370.41 |
| Method-resolution process CPU (ms, detailed) | 574.92 | 444.24 |
| Complete reference-validation process CPU (ms) | 732.05 | 601.53 |
| Complete reference-validation requested bytes (MiB) | 1,468.72 | 472.64 |
| Whole original-scope load process CPU (ms) | 2,467.34 | 2,334.65 |

Of 46,279 successful call queries, 29,627 (64.0%) returned a borrowed declaring identity and 16,652 (36.0%) used owned resolution. The clone counter counts calls to the function operand mapper, including losing candidates and additional validation passes. The reduction of 50,252 clones is therefore larger than the number of borrowed winners. Detailed resolution CPU is the median of two separate allocation-instrumented runs per policy. The complete validation CPU uses fresh processes with per-lookup clocks and allocation counters disabled. These measurements overlap and should be compared within each row. Requested bytes measure cumulative native allocator requests.

| Fresh process, median (s) | Full | Identity projection |
| --- | ---: | ---: |
| First application output | 3.570 | 3.445 |
| Listener ready | 4.573 | 4.445 |
| First verified response | 4.832 | 4.704 |

Three serial pairs ran in alternating order after the checks and diagnostic profiles. Both configurations use the same release executable, inputs and loopback client. The first-response milestone includes the complete status and body check. This workload still takes several seconds to reach the application.

## Which candidates can be borrowed?

Both policies use the same source-aware lookup, including the preference for local internal calls. Both use the same candidate enumeration and check the definition ID, instance flag, generic arity, owner, import namespace, producer revision and effective return contract. Parameter matching, constraints and ambiguity checks stay in their original positions. Selection still examines subsequent candidates after the first match. The source manifest and visibility checks run against the current load set.

For a method on a nongeneric owner with empty method substitution, the selector uses the shared read-only operand visitor. It borrows an identified declaration when all type operands are provably preserved by substitution. That decision includes operands in instructions. Dependent signatures, boxed adapters, tuple revalidation, return projections, method type parameters, excessive type depth, and closed generic substitutions use the original materializing path. Structural function contracts keep their existing synthesis and validation. Missing or synthesized definition identities also use the original path. This policy works with both symbolic and explicitly bound calls.

One regression deliberately places an invalid body operand in a candidate whose parameter list would later fail to match. The body error must win over the later matching definition. Another pins an explicit producer row, then changes the import namespace, return type or row. A source-local internal call and a pinned foreign definition with the same signature select different producers. A further regression exercises a boxed generic adapter whose invalid branch target is detected during rewriting. The constructor suite includes a new obligation introduced by an unused application call. All four selector regressions, eleven constructor tests, eight direct-reference tests and six visibility tests passed.

## Relation to effective signatures

The shared part is the candidate-selection result, a borrowed or owned method with the same binding and diagnostic semantics. Reference validation projects the stable identity or structural owner. A verifier that needs an effective signature could project parameter types, return type and argument flags from that same result. Its lifetime and shape requirements differ. This experiment leaves the [effective-signature prototype](../argument-flow-signatures/README.md) separate. Executable publication still requires its own substitution, ABI and GC evidence.

## Reproduction

Build the macOS ARM64 release codegen with `--features experimental-framework-facts`. Supply the frozen conditional HTTP suite, SDK and matching JIT host from the [borrowed source-row qualification](../source-rows/README.md). Python requires cbor2. Run from this directory with a fresh work directory.

```sh
python3 profile.py --work "$NEW_WORK" --out "$HTTP_SUITE" --sdk "$SDK" \
    --codegen "$EXPERIMENTAL_CODEGEN" --host "$JIT_HOST"
python3 ../source-rows/summarize.py --work "$NEW_WORK" --output results.json
```

All configurations use borrowed source normalization, direct typed verification and the same mixed execution tier. No validation receipts are read or written. An independent audit reruns full resolution at each projected call and compares the full fault or the exact identity and effective owner. The driver checks the ordered verification report, constructor census, publication sequence, complete HTTP bodies and first pre-entry diagnostic. The load-error comparison covers unused invalid IL, competing errors, an untaken missing call, invalid generic substitution and a malformed transitive body. This loader reports its first fault. The packager also checks outcomes against the earlier full verifier. [Measurements and input fingerprints](results.json)
