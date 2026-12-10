# Neo.Web result alternatives — 2026-12-10

This author-directed slice replaces the fixed response union with
`Neo.Web.Http.HttpResult`, concrete outcomes and standard Raven `Results` unions
for two through six alternatives. It removes the old API and migrates framework
consumers, the reference application, its tests and the benchmark. General value
mapping through DI-resolved middleware is a separate proposal, not implemented.

## Independently qualified prerequisites

The work starts on neoCLR main with stable Raven-main source revision
`544e0ed8a0f142596aad375d36778e46787817e0`; it requires no bootstrap compiler changes.
Seven preceding commits were independently validated and pushed to main and the
clean `codex/raven-bootstrap` worktree before this Web slice:

- `3359b94b3`: [native zero-default value arrays](../native-value-arrays-20261210/README.md).
- `53275cf97`: [imported generic value-owner bounds](../imported-value-bounds-20261210/README.md).
- `52fc89f49`: [type-erased task completion](../task-completion-20261210/README.md).
- `9425364b2`: [generic boxed-value interface views](../native-generic-boxing-20261210/README.md).
- `943795f7c`: [macOS native text linkage](../native-text-link-20261210/README.md).
- `85ae55422`: GC-layout test fixture maintenance, closing the initial unit-build blocker.
- `4d932b835`: [dynamic invocation result boxes](../native-dynamic-result-boxing-20261210/README.md).

Raven's corresponding bridge documentation is on
`codex/http-result-union-notes` (commits `168dddb28`, `cd15afdd8`, `001a1d469`,
`9222d46a2`, `1425c72a4`).
Raven compiler source remains unchanged. `toolchain.json` identifies the executable and
library hashes; compressed bundle and build evidence preserve the inputs.

## Contract checks

`verify-contracts.py` compiles separate consumers against the built library:

- Implicit concrete returns and inferred `Http.Ok(let value)` matching compile.
- A queued asynchronous union result is observed through TaskCompletion.
- An undeclared outcome rejects with RAV1503, a non-result generic argument with
  RAV0320, and a non-exhaustive match with RAV2100.
- Both executable controls return the expected 42 in the interpreter.

See `contracts.json`, `interpreter.json` and the individual compiler logs.
The migrated benchmark compiles (`benchmark-compile.log`). The native framework
consumer additionally exercises all arities, custom result execution, synchronous
and asynchronous dispatch, cancellation and scoped-service cleanup.

Reproduce the controls and native consumer using a matching development bundle:

```sh
python3 docs/validation/web-results-20261210/verify-contracts.py --help
python3 scripts/validate-neo-web.py --bundle <bundle> --output <fresh-output> \
  --codegen target/release/neoclr-codegen --mode native
```

## Final native qualification

`native.json` combines focused successful checks of all three consumers. The
framework and unit results are reused from their passing run; the HTTP sample is
rebuilt after the final dynamic-result fix:

- Framework: 12/12 tests pass, including custom/async union dispatch, cancellation,
  scope ownership, middleware and server-provider controls.
- Reference app: 31 HTTP/disconnect checks pass, followed by clean shutdown
  and configured file-logger verification.
- Sample tests: 4/4 pass, including direct handler matching and awaited results.

`native-builds.json.gz` records commands, input hashes, host/toolchain details and
executable hashes; verbose code-generator stdout is represented by its digest.
The ordinary logs retain the observed test output. This is native macOS arm64
qualification, not an unrun operating-system or JIT matrix.

## API reference

The native snapshot is rendered from the Neo.Web image used by the passing
framework and sample-unit checks, with matching source-core libraries. The later
HTTP sample rebuild uses identical Web sources; each build has its own receipt. The snapshot selects HttpResult, concrete
outcomes, factories, all Results arities and their members. The manual reference
and namespace supplement document inferred patterns, migration, execution and
current writer limits. `api-check.log` records the successful reference/source
fingerprint check. No website build or publication was needed or performed.

## Qualification boundaries

Built-in Ok/Created payload writing remains UTF-8 string-only; typed non-string
payloads are inspectable but execution reports InvalidOptions. JSON response
serialization and OpenAPI metadata are not added. No performance claim is made.

Earlier full interpreter attempts did not qualify the HTTP consumer: 11 of 12
framework tests passed before an HTTP timeout, and the sample's HTTP run closed a
connection after earlier routes passed. The sample's four isolated tests passed
in the interpreter. These timed attempts are not evidence of full interpreter HTTP
support. Initial native attempts exposed the independently corrected value-array
backend gap. A later run exposed generic boxing losing interface identity
(10/12 framework tests passed) and a sample-test host link failure; the two later
prerequisites correct these independently. An abandoned reflective task adapter encountered unsupported
ReflectionInvoke lowering and was replaced with TaskCompletion. The final adapter
does not depend on reflection invocation.

The subsequent native run passed 12 framework tests and 4 sample tests, but its
synchronous sample union endpoint still returned 500. The separately qualified
dynamic-invocation correction retains the interface methods for adapter-generated
result boxes; the focused HTTP sample rerun qualifies that final path.
