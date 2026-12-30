# Borrowing function operands in linked signature validation

Access and module-reference validation started using borrowed function operands in production at `1b4754046`. This comparison uses those validators in **both** configurations. Its only policy switch selects the operand walk for the linked validator's function-return projection checks.

## Why the linked check can borrow

The callback checks each operand against the owner's and method's generic constraints. On success it previously returned a clone of the same type. The caller immediately discarded the mapped function. The mapper also validated and materialized a dependent function signature between the return operand and the generic constraints. That validation can fail. The shared visitor validates the same shape at the same point. The remaining operands are constraints, explicit implementations and instructions, none of which depend on copied parameter or return fields.

Later checks deliberately read the original declaration. In particular, they compare its parameter, return and output fields with the dependent shape. Substituting a materialized copy there could silently accept an inconsistent declaration. The regression exercises that mismatch, an invalid projection nested inside a body type token, and the precedence of a malformed shape. The existing traversal test separately exercises an earlier callback failure. [Linked validator](../../../../src/vm.rs) · [First-error regression](../../../../src/vm_linked_signature_tests.rs) · [Ordered operand audit](../read-only-validation/README.md#correctness-evidence)

## Measurements

| Input | JIT | Median CPU, map → borrow (ms) | Pairs with lower CPU | Allocation calls saved | Requested MiB saved |
|---|---|---:|---:|---:|---:|
| entry | eager | 34.3 → 17.4 | 4/4 | 180,998 | 58.44 |
| entry | lazy | 34.9 → 21.7 | 4/4 | 180,998 | 58.44 |
| reflection | eager | 28.7 → 13.3 | 4/4 | 181,095 | 58.47 |
| reflection | lazy | 26.0 → 13.1 | 4/4 | 181,095 | 58.47 |
| http | eager | 66.4 → 29.6 | 4/4 | 554,325 | 172.81 |
| http | lazy | 68.8 → 32.8 | 4/4 | 554,325 | 172.81 |

One warm-up and four measured fresh processes per engine, input and policy. Runs were serial, alternating engine and policy order on an Apple M1. A separate local test compilation overlapped the early trials. CPU is process CPU around the entire original-scope function-signatures phase, including declaration comparisons and signature indexes. Allocation counts and cumulative requested bytes come from the Rust allocator. Both policies use one fingerprinted executable. These measurements quantify an additional validation saving; they do not establish an end-to-end startup or peak-memory improvement. [Individual trials](trials.jsonl) · [Input fingerprints](../read-only-validation/inputs.json)

## Other inspection candidates

| Site | What it constructs today | Question for an independent experiment |
|---|---|---|
| Dynamic-access analysis | Maps a reachable function to check type arguments, accumulates a report, and discards the mapped function. The same analysis also clones a resolved call into a one-item vector before deciding whether to follow it. | Measure the operand walk and call handling separately. Compare the complete retention report, diagnostics and reachable definitions. [Analysis](../../../../src/dynamic_access.rs) |
| Structural composition validation | Clones a function and clears its bounds to detect compound executable operands. In some cases it clones the function again, replaces its body with one instruction, and discards the result of mapping it. | Count these copies on ordinary and compound-heavy inputs. Bounds are deliberately excluded in the first walk. Check which signature fields survive the single-instruction construction and preserve diagnostic precedence before changing its coverage. [Composition checks](../../../../src/compositions.rs) |
| Property access and reference validation | Clones and maps a property to inspect the types it mentions. | Count properties and compare accessor operand coverage and first failures on invalid declarations. [Access](../../../../src/access.rs) · [References](../../../../src/references.rs) |
| Call-signature access and stack effects | Resolve a potentially substituted function with a body to check visibility or read the no-result flag. | Determine which substitution, interop and resolution errors a signature-only query must still surface. Actual invocation consumes the substituted signature. [Call access](../../../../src/access.rs) · [Stack effects](../../../../src/verifier.rs) |

## Reproduction

In a disposable checkout of `ebea1224d`, apply the [combined phase probe](../combined-link/probe.patch) and the [original visitor probe](../read-only-validation/prototype.patch) with `git apply --unidiff-zero`. Restore `src/access.rs`, `src/references.rs` and `src/metadata.rs` from `1b4754046` to install the production baseline, then apply [the signature comparison switch](probe.patch) the same way. Build with `cargo build --release -p neoclr-codegen`. Run [the measurement driver](measure.py) with the startup suite's `--sdk`, `--out`, `--host`, the instrumented `--codegen` and a fresh `--results` path. The probe reads `BORROW_SIGNATURES` once per validation. Production always borrows and has no switch.

Each empty-entry and reflection run executes the program. Separate audit processes compare the complete bound module, selected NEOX module and JSON selection report byte for byte. Timed HTTP runs stop at original-scope verification; the paired HTTP audit compares the complete bound module. All artifact serialization is outside the timing trials.

The focused production regression commands are:

```sh
cargo test --release -p neoclr --lib traversal_regression
cargo test --release -p neoclr --lib linked_signature_tests
cargo test --release -p neoclr --test read_only_validation --test references \
  --test accessibility --test type_visibility --test dependent_function_methods \
  --test function_kind_constraints --test function_types
```

The independent operand audit also matched 156,700 visits in 9,353 functions, including 261 descriptive type-token operands, against the pre-adoption mapper. The six paired artifact audits reproduced the earlier [reference hashes](../read-only-validation/trials.jsonl).

Both focused unit regressions and all 50 tests across the seven integration suites passed. The full crate unit suite had 462 passes, five ignored tests and 16 failures. A clean checkout of the pre-adoption commit `fcceea106` reproduced the same 16 failures by test name and diagnostic. Five socket tests and eleven string tests fail while assembling the legacy bootstrap fixture with `reflection member signature mismatch`.

A separate lazy-JIT run with all three production walks borrowing served two verified `GET /hello/Ada` responses over loopback. Its complete selected module (streamed JSON), bound module and selection report reproduced all three [HTTP artifact hashes](../read-only-validation/http-smoke.json).
