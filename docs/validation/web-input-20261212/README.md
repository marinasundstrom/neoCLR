# Request formatter validation — 2026-12-12

Native macOS ARM64 execution used the stable Raven main compiler baseline
`544e0ed8a0f142596aad375d36778e46787817e0` and the release code generator.
The input bundle includes the System.Data.Xml rebuild from the preceding
[output slice](../web-xml-20261212/README.md). Run
`scripts/validate-neo-web.py --mode native` against that bundle with separate
output directories for the tests, sample and sample-tests components.
The local harness allowed 2,400 seconds per build and 2,100 per build command.
The sample and its handler tests built sequentially to avoid competing writes
to their shared project dependency. WebDemo now runs for 180 seconds during
native validation to accommodate the additional requests.

[Live HTTP results](responses.json) cover 53 checks including the final peer
disconnect, followed by clean shutdown and configured file logging. Both JSON
and XML requests bound GreetingInput. The same endpoint returned JSON for an
XML request and XML for a JSON request. The scalar endpoint rejected invalid
UTF-8, a document over 1,024 bytes, incorrect syntax and unsupported charsets.
The [four sample tests](sample-tests.log) exercise handlers directly.

All [19 framework tests](tests.log) passed. Coverage includes input and output
opt-in isolation, exact
registration precedence over structured suffixes, scoped disposal, duplicate,
malformed and missing Content-Type, invalid bodies and frozen registration.
The [build fingerprints](results.json) identify the executables and libraries.
The live sample build began before framework test edits were complete. Only
framework test files differed in that inventory. Its Neo.Web and sample sources
match the final tree. The framework and handler test inventories include all edits.
The native API snapshot and RavenDoc fingerprint check passed. No JIT, interpreter,
other operating system or website deployment qualification is implied.
