# Endpoint discovery — 2026-12-12

The author identified versioning, route groups and eventual OpenAPI generation
as consumers of endpoint contracts. This check covers discovery, binding and
dispatch. Literal versioned paths exercise separate registrations. No version
selection, route group API or OpenAPI generation is claimed.

Use the stable Raven main compiler baseline
`544e0ed8a0f142596aad375d36778e46787817e0`, the release code generator and
the input bundle from [request formatter validation](../web-input-20261212/README.md).
Build with `scripts/validate-neo-web.py --mode native`, selecting the tests and
sample components in separate output directories. Local timeouts were extended
to 2,400 seconds per build and 2,100 per build command. The first implementation
used a null constructor argument which failed native emission with NEOMETA001.
The registration now holds an explicit Optional of the existing handler plan.
The API metadata renderer and RavenDoc fingerprint check passed.

WebDemo's `--list-endpoints` mode also ran with the interpreter against the
same sample assembly, its project module and all bundle modules. The first
attempt timed out after 300 seconds without output. With a 1,200-second limit
and `env -i PATH=/usr/bin:/bin DOTNET_ENVIRONMENT=Production`, the retry
listed 18 mapped endpoints and exited successfully. This interpreter check
only covers the listing. It does not qualify interpreter HTTP or JIT execution.

The native and interpreter [endpoint listings](endpoints.log) matched byte for
byte. [All 53 live checks](responses.json) passed, including method selection,
negotiated content, disconnect handling and clean shutdown. No sample handler
logic changed. The previous direct handler results remain applicable.

The [first native suite](tests.log) passed 19 of 20 tests. The HTTP consumer
reported a text request timeout. Two runs of the same executable with the
minimal environment above reproduced it ([first](retry.log), [second](retry2.log)).
The preceding request-formatter suite binary also [timed out](baseline.log)
in that test under the same minimal environment. With the normal process
environment and NeoClrBundleRoot pointing to the test bundle, the unchanged
new executable [passed all 20 tests](standard.log). The timeout cause remains
unconfirmed. [Executable fingerprints](results.json) identify the final builds.

The suite covers registration order and isolation, rejected overlaps, typed and
context routes, injected services, body and alias metadata, asynchronous results,
partial status inference, and the selected endpoint inside the handler and
around middleware dispatch. A miss or method mismatch has no selected endpoint.
