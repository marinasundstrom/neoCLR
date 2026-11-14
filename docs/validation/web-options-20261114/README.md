# Neo.Web server options — 2026-11-14

Author-directed framework consumer of Neo.Options: configuration and code callbacks
configure the listener serving mapped endpoints, without a separate legacy WebHost
or Startup model. Defaults bind from Server:Address/Port/Backlog, then ordered
ConfigureWebServer callbacks apply. Build resolves default Options, validates and
copies the primitives into the application. Listener rebinding is not implemented.

## Focused qualification

The native framework consumer contains nine tests, retaining existing endpoint,
request/lifetime and cancellation coverage. Two new tests cover section binding,
ordered callbacks, DI options resolution, reload-versus-startup capture, malformed
integers, integer overflow and invalid listener ranges. The existing HTTP test now
mutates the resolved options after Build before successfully serving requests,
confirming that the application's copied transport settings remain independent.

The reference web app loads its Server section from appsettings.json. A supplied
port argument registers a code override. The existing independent HTTP runner
exercises routes, binding, request cancellation and configured asynchronous file
output through graceful shutdown. All nine framework tests and all 31 sample HTTP checks pass, with process exit zero
and file-log draining. See framework-results.json and sample-results.json for
outcomes and fingerprints. The API audit uses the sample bundle; the framework
consumer uses a separate build of the same library sources/compiler.
The validation is native macOS ARM64; unchanged Options/DI/configuration mechanics
reuse their three-mode qualification. No Windows, throughput or live rebind claim.

Reproduce against the qualified DI-configuration bundle:

```sh
python3 scripts/validate-neo-web.py --bundle <matching-bundle> \
  --output <fresh-directory> --mode native --component tests --component sample
```

The validator now allows 600 seconds per build step and a 60-second native sample
lifetime, following the previously observed build/lifetime cutoffs. A direct local
project build initially found stale System.Web outputs; the qualified build uses
the verified bundle references, as the validator is designed to do. No runtime or
compiler changes are inferred from that stale-reference failure. The first framework
run passed its seven existing cases but exposed that the two new tests also needed
explicit TestSuite registration; the final framework run includes all nine. The
sample port override was changed to an immutable local after the native compiler
rejected capturing the original mutable local. Final evidence uses the corrected
sample and explicit test registrations.

API rendering uses the matching staged Neo.Web assembly, adds ConfigureWebServer,
removes the mutable builder.Server member and documents startup capture. The native
extension-container supplement supplies its declaration link. Source/API checks
pass (four snapshot checks, four layout checks and the reference/source check),
recorded alongside the consumer reports; no website build is required.

See [the contract](../../../api-docs/neo-web.md#webserveroptions) and the
[design comparison](../../design/neo-web.md#author-directed-server-options-2026-11-14).
