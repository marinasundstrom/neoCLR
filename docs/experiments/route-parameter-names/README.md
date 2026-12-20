# Route parameter names during versioned OpenAPI generation

The benchmark registers two shared GET endpoints, one literal and one with two
captures, plus an item route under each of v1 and v2. Each document describes
three operations. It calls `WebApplication.GenerateOpenApi` directly so that
every iteration regenerates a document. The HTTP endpoint registered by
`MapOpenApi` has its own document cache.

## Allocation results

The same guest executable and runtime modules ran with two builds of System.Web
using the Raven-main compiler on macOS ARM64. The baseline uses the source at
`fb326414c`. Both versions return the same ordered names and generate identical
v1 and v2 JSON. Counts are total tracked interpreter heap objects per process.

| Workload | Fresh list on each read | Lazy FrozenList |
| --- | ---: | ---: |
| Register routes only | 1,156 | 1,180 |
| Register and generate v1 and v2 once | 1,862 | 1,839 |
| Register and generate v1 and v2 four times | 3,854 | 3,633 |
| Per additional document after the first pair | 332 | 299 |

The per-document figure divides the difference between the last two process
totals by six. Registration alone costs 24 more objects because version
registration inspects some patterns. By the end of the first pair the cache
has saved 23 objects overall. Later documents allocate 33 fewer objects each
(9.9%). Peak tracked objects in the eight-document run rose from 978 to 996.
Elapsed time was outside the measurement.

A parsed pattern pays for the frozen sequence only when a caller inspects its
capture names. Subsequent descriptor snapshots refer to the same parsed
pattern. OpenAPI can reuse the names while normalizing path shapes and
emitting parameters. Each route match continues to own its captured values.

## Reproduction

Build [Native.rvnproj](Native.rvnproj) against the development bundle. Run
RouteParameterNames.dll with `neoclr run`, loading the bundle system image,
object root and modules. For the baseline, substitute the earlier System.Web.dll
built against the same dependencies.

Run separate interpreter processes with
`--execution interpreter --gc mark-sweep --gc-stats --instructions 200000000`
and application arguments `-- setup`, `-- once`, and `-- repeated`. Read
`GC: allocated` from stderr. The program writes each version's first document
on its own line and checks subsequent documents against it. Compare stdout
across builds. Each document should contain the shared paths and only its
version's item path. The path parameters are `team`, then `item` on the shared
route and `id` on the versioned route.

Run `-- verify` with the updated library on the interpreter and JIT. This
also checks the read-only list and its reuse for root, literal and multi-capture
patterns, including case, order and matched values. Both engines passed. Their
v1 and v2 output matched the baseline byte for byte. The JIT emitted its
usual dynamic-member retention warnings during OpenAPI compilation.
