# DI result mapping — 2026-12-10

The author selected built-in middleware resolving DI mappers, with payload 200,
unit 204, absent Optional 404 and sanitized unmapped error 500 defaults. Ordinary
domain objects can select custom headers/status/body; standard Result/Optional
normalization is an additional built-in adapter. Explicit HttpResult values bypass
mapping. See the [API contract](../../../api-docs/neo-web.md#result-mapping-middleware-development)
and [design comparison](../../design/neo-web.md#built-in-result-mapping-author-selected-implementation-2026-12-10).

Prerequisites are separately committed and qualified: [erased standard outcomes](../outcome-values-20261210/README.md)
[native type capacity](../native-mapping-capacity-20261210/README.md), and
[bounded descriptor groups](../native-descriptor-groups-20261210/README.md).
The stable Raven-main source baseline remains 544e0ed8a0f142596aad375d36778e46787817e0;
no bootstrap-only compiler support or new bridge encoding is used.

Focused coverage includes scalar/text/unit/null payloads, Result success/error,
Some/None/Some(null), nested normalization, asynchronous handlers, explicit HTTP
responses, exact type/method and whole-carrier precedence, arbitrary methods,
ordinary domain-object headers, runtime-type selection, lazy scoped mappers,
awaited response execution, outer middleware ordering, activation failure,
sanitized failures and cancellation disposal. The sample retains direct handler
unit tests and live HTTP checks, including mapped domain errors and a download
header. DTO JSON output retains existing serializer/retention limitations.

Native consumer results and compact build evidence are recorded alongside this
report. The native API reference includes every new public type/member; its
snapshot check is run without an unrelated website build. Full interpreter/JIT
HTTP qualification is not claimed by this bounded native validation.

A diagnostic interpreter entry point running only the three mapping contracts
did not complete within 300 seconds ([record](interpreter.json)). It is not
counted as passing evidence; this run does not establish the timeout cause.

## Qualification outcome

Native validation passes **15 framework tests, 4 sample tests, and 36 live
HTTP/disconnect checks**. The [combined record](results.json) retains each run's
identity, component source hashes and tool hashes. Framework evidence comes from
`framework-v10`; unchanged sample components come from `validation-v9`. Relevant
source hashes were checked against this checkout before collecting the evidence.
The API snapshot/source-fingerprint check also passes.

The earlier v9 framework fixture exited through the active-application disposal
guard while evaluating an inline awaited assertion. The final fixture separates
awaited body reads from assertions and places assertions in helpers so the owning
wrapper always stops and joins the application before returning a test failure.
The mapper implementation did not change between these two native runs. This is
not a claim that the underlying compiler cleanup behavior has been independently
qualified or fixed; the earlier whole-run failure is preserved in the combined
record instead of being presented as an overall pass.

Build records are compressed and replace oversized compiler stdout/stderr with
SHA-256 digests. Execution logs are included directly. Content negotiation remains
a subsequent slice; these checks establish the current text/JSON writer only.
