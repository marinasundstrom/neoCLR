# Where the Shipping relationship catalogue spends construction time

## Construction profile

| Construction phase | CPU seconds, two runs | Allocation calls | Requested bytes | Distinct evaluated pairs | Matching pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Load-time preflight | 0.0051 | 12,773 | 2,076,621 | — | — |
| Canonical identities and flags | 0.0036–0.0037 | 33 | 238,310 | — | — |
| Native handle mapping | 0.0017–0.0021 | 3,770 | 893,555 | — | — |
| Ordinary closure and projections | 0.0159–0.0183 | 64,629 | 9,194,054 | — | — |
| Composition pairs | 0.9389–1.0186 | 1,990,189 | 335,764,097 | 109,616 | 56 |
| Variant/native interface targets | 12.9777–13.6191 | 48,786,530 | 6,894,068,370 | 2,221,050 | 4,846 |
| Sort, deduplicate and pack | 0.0011–0.0012 | 1 | 30,308 | — | — |

## Shipping through the first quote

| Measurement | Compact control | Profiled compact catalogue |
| --- | ---: | ---: |
| Relationship preparation CPU (s) | 13.37–13.38 | 13.97–14.71 |
| First query CPU (ms) | 178.20–190.91 | 177.08–189.75 |
| Fourteen repeated queries combined (ms CPU) | 0.266–0.305 | 0.257–0.385 |
| Listener elapsed (s) | 219.60–235.60 | 219.61–253.53 |
| First verified page elapsed (s) | 228.01–243.83 | 228.11–264.75 |
| First verified quote elapsed (s) | 231.84–247.85 | 232.01–269.54 |
| Process CPU through quote (s) | 223.90–236.04 | 225.68–254.19 |
| Peak process RSS (MiB) | 2,501–2,665 | 2,358–2,477 |

Elapsed times include complete link export and the local database round trip. The first query starts inside the primary generated helper and can include compilation of its continuations. The per-call CPU clock ends before writing the edge classification. The profiling executable includes allocator hooks throughout the process. Its startup timings quantify observer cost and host variability; they are not an optimized runtime comparison.

## Method

The control is the [immutable catalogue experiment](../relationship-catalogue/README.md) at frozen runtime revision `97b130f08`. The [diagnostic patch](profile.patch) adds measurement to the same builder, evaluator and resolver. It preserves the order of target visits, including the first error from any candidate. The original matrix supplies the exhaustive oracle. All processes verify the same 26 immutable inputs, use fresh loopback ports and query the local PostgreSQL fixture.

The timing series uses fresh LazyJIT processes in profile, control, control, profile order. An initial control during tool compilation used the current checkout’s edited HTML and is excluded. Its quote value matched, but the body hashes differed. The qualifying series uses a private copy of the [six historical static assets](asset-fingerprints.json). Production-style timings here mean the low-overhead **experimental catalogue control**. They include the same link export and query trace as the earlier experiment.

Phase scopes bracket batches of consecutive exceptional targets of the same kind for each source. CPU is macOS process CPU, including any other active thread. A Rust system allocator wrapper counts allocation, zeroed allocation and reallocation calls on the construction thread while a scope is active. Each reallocation contributes the new requested size. Free calls, allocator overhead, native library allocations and allocations outside those scopes are excluded. The initial row-vector reservation and setup are outside the phase scopes. Handle mapping includes construction of the temporary token dictionary and the final owned handle array. Identity includes canonicalization, row classification and exceptional-target discovery. Ordinary closure includes nominal array projection and base-chain traversal. Finalization includes sorting, deduplication and packing. Small scopes contain instrumentation overhead.

A separate audit counts distinct semantic operands using full type equality, compares every closed pair to the matrix and challenges the first quote with a reversed pair. Its temporary dictionaries are dropped after construction. Audit CPU and allocations are excluded from the timing series. An exceptional top-level pair is visited exactly once because the builder canonicalizes sources and targets before splitting the two disjoint loops. A closure request counts a request for a substituted interface list, including any lookups served by existing runtime machinery. Repeated leaf operands count calls to the reference-only predicate beneath composition combinators. They are distinguishable from repeated top-level queries.

## Where repeated work occurs

At listener readiness Shipping had traversed **12 distinct stored edges** and taken six distinct identity shortcuts. All twelve edges were ordinary. The first page repeated an identity check. The verified quote repeated the rates-service edge. Through the quote, 32 calls covered the same 18 distinct ordered pairs: six identity shortcuts and twelve stored edges (0.16% of the catalogue’s 7,577 edges). None of the exercised pairs required a composition or variant target.

The two exceptional loops evaluated **2,330,666 distinct ordered pairs** with zero top-level repeats. Of the 109,616 composition pairs, 56 matched. Of the 2,221,050 variant-interface pairs, 4,846 matched. The ordinary pass appended another 5,214 edges. Sorting removed 2,539 duplicate insertions and left **7,577 distinct stored edges**. Stored-edge counts exclude additional relationships answered by the identity and Object shortcuts.

| Nested operation | Calls | Distinct operands | Repeats |
| --- | ---: | ---: | ---: |
| Interface closure during ordinary processing | 3,303 | 3,291 receivers | 12 |
| Interface closure during composition processing | 10,483 | 18 receivers | 10,465 |
| Interface closure during variant processing | 2,179,000 | 3,291 receivers | 2,175,709 |
| Reference-only leaf check beneath a composition | 198,824 | 112,541 ordered pairs | 86,283 |

The variant loop repeatedly asks for the same receiver’s substituted interface list while iterating over different targets. Even a hit in the existing lookup service produces an owned vector of views for the caller. The counts measure repeated requests for that list; they do not establish how many missed the service’s bounded internal table.

## What an on-demand rule would have to preserve

A compound descriptor could encode a union or intersection tag plus a slice of canonical operand IDs. Evaluation would follow the existing structural rule order. A union source requires all alternatives, an intersection target requires all constraints, a union target accepts any alternative, and an intersection source can supply any constituent. Leaf checks use ordinary *reference* assignment. For example, an interface leaf may require verifying the members of the selected implementation. The top-level catalogue also models boxing and has a broader Object shortcut. Calling its ordinary query for every leaf would change answers. A source-free rule would need qualified reference-only leaf data and identities for constituents absent from the exposed handle set. Load-time composition and inheritance validation would still have to complete before serving a query.

A variance descriptor needs the original nominal family, ordered concrete argument IDs and variance per slot, including source identity for lowered native interfaces. A receiver must expose its exact substituted interface views. Exact matches take precedence. Otherwise precisely one compatible view can succeed, even if several views share the same family. Unequal value arguments do not box; reference conversions include direction, generic nesting, nominal array projections and the existing depth bound. A rule would need all this information to remain available after source disposal. A family-level rejection may save work, but family membership alone cannot establish a positive result.

Shipping has 16 closed unions with 42 immediate member slots and no closed intersection as a top-level descriptor. Every member already has a catalogue identity. It has 650 closed variant-interface targets drawn from nine ordinary interface definitions, with one argument slot each. All their arguments already have catalogue identities. The frozen target list contains no erased native-interface descriptor. These counts establish descriptor representability for this workload; exact member conformance, recursive reference conversion and unexercised native cases still need their own correctness evidence.

## Smallest follow-up worth measuring

Compute the substituted interface closure **once for the current projected receiver**, then let the existing variant selector inspect that borrowed slice for successive targets. Share its exact-match-first and single-compatible-view rules with the current `implemented_view` path. Keep identity, indirect types, object and nominal-array shortcuts in their existing order. A closure error must continue to produce the original outcome at each call site. Release the slice at the end of that source row. This experiment would change construction only, leaving the published catalogue, query ABI and load-time preflight in place.

Measure the reduction in closure materializations, requested bytes and whole construction CPU, and repeat the all-pairs and diagnostic comparisons. A count of repeated closure requests does not measure the remaining per-target compatibility cost. Prototype fully deferred composition or variance descriptors only if that smaller construction change leaves enough cost to justify an additional query-time semantic contract.

## Reproduction

Apply `profile.patch` with `git apply --unidiff-zero` to the [previous prototype](../relationship-catalogue/README.md#reproduction), then build a separate release `neoclr-codegen` on macOS. Run [the Shipping driver](../relationship-catalogue/measure.py) with `--policy compact` and the same frozen manifest, assets, launch command and PostgreSQL fixture. All six static assets match `samples/web/shipping` at commit `022bc6d858`. Use directories `measured1`, `direct1`, `direct2`, `measured2` for the two executables in that order. Run the separate diagnostic executable with `RC_CENSUS=1`, `--audit --challenge` and the directory `audit`. Run `python3 summarize.py DIRECTORY` to verify outputs, fingerprints, phase counts and diagnostics. [Machine-readable measurements](results.json)

## Qualification

All 11,792,356 closed answers matched the semantic matrix (13,267 positive and 11,779,089 negative). The reversed rates-service pair was negative. The focused catalogue fixtures, five relationship tests, two open-query fixtures and two load-diagnostic tests passed; the last two were run with each policy. All five malformed CLI diagnostics also matched the frozen run byte for byte when captured with the existing diagnostic harness. The regular CLI fixture’s stale expected substring is documented in the [control report](../relationship-catalogue/README.md#correctness-evidence).
