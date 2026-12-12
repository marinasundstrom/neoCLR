# Route group validation — 2026-12-12

Native macOS ARM64 validation used the stable Raven main compiler baseline
`544e0ed8a0f142596aad375d36778e46787817e0` and the release code generator.
Use the same System.Data input bundle as [endpoint discovery](../web-endpoints-20261212/README.md)
and run `scripts/validate-neo-web.py --mode native` for tests, sample and
sample-tests with separate output directories. The two sample projects use a
shared project dependency, so their builds ran sequentially. Local limits
were 4,800 seconds per build and 3,600 per build command. The first local
harness setting exceeded the build tool's timeout range and was corrected
before native compilation. RavenDoc rendered RouteGroup and both Map overloads.
The API snapshot and source fingerprint check passed.

The interpreter ran the WebDemo assembly and its project module with all
bundle modules and `--list-endpoints` under
`env -i PATH=/usr/bin:/bin DOTNET_ENVIRONMENT=Production`. The output contains
19 endpoints, including the full nested route and both /hello routes.
This checks interpreter registration and discovery only. No interpreter
HTTP, JIT or other operating system qualification is implied.

The native and interpreter [listings](endpoints.log) were identical. The
[56 live checks](responses.json) include nested capture decoding, invalid
integer conversion, method mismatch, literal priority under /hello, disconnect
handling and shutdown. [All four direct sample tests](sample-tests.log) passed.
The [framework test run](tests.log) passed 20 of 21 including the new group
contract and in-process checks. It exercised nested groups, shared separators,
an empty child, escaped braces, capture aliases, independent binding of a reused
handler, ambiguity with a direct route and a sibling, the combined segment limit,
atomic publication, selected route metadata and frozen registration.

The live framework HTTP consumer timed out on a text request. This also
occurred in the [preceding slice](../web-endpoints-20261212/README.md).
The unchanged executable failed the same test on three further runs. The
[first retry](retry.log) reported a failed request to /choice/7. A
[minimal environment run](minimal.log) and [normal environment run](standard.log)
reported text request timeouts. All four executions passed the other 20 tests.
This consumer maps its routes directly and does not use a group. The failure
cause remains unconfirmed. Full framework qualification remains open.
See [build fingerprints](results.json).
