# Negotiated output — 2026-12-10

This bounded Neo.Web slice selects enabled output formatters through Accept and an
optional payload-result ContentType. It preserves manual response control, awaits
formatters within request scope, and keeps representation/service metadata separate
from activation. See the [API](../../../api-docs/neo-web.md#negotiated-output-formatting-development)
and [design comparisons](../../design/neo-web.md#negotiated-output-and-endpoint-metadata-direction-2026-12-10).

Stable Raven-main source 544e0ed8a0f142596aad375d36778e46787817e0 remains the compiler
baseline. No bootstrap-only compiler support or new bridge encoding is required.
Native validation covers the framework and sample; no broader interpreter/JIT or
cross-platform qualification is inferred. The earlier mapping interpreter timeout
is not reclassified by this work.

Coverage includes absent/empty/repeated Accept, quality and specificity, wildcard
exclusions, quoted parameters, unsupported charsets/formats, malformed q values,
explicit ContentType conflicts, custom integer XML, manual HTML, bodyless statuses,
Vary preservation, static metadata inspection, frozen configuration, duplicate and
invalid registrations, request-scoped lifetime through awaited writing, missing
services, incorrect formatter content types and cancellation.

The output path is deliberately separate from input binding. System.Data.Xml,
general XML serialization, input formatter registration, public endpoint metadata
and OpenAPI generation are not implemented here. The author selected System.Data.Xml
next. The sample's small integer XML vocabulary only qualifies formatter extensibility.

The stable emitter rejects enumerator cleanup within this new asynchronous selection
body. Selection is synchronous and separate from asynchronous Write, so its scoped
iterators finish before awaiting the formatter. This uses the existing stable compiler
contract and is not a claim that general async cleanup emission has been fixed.

## Native results confirmed on 2026-12-12

All 16 framework tests and 4 sample tests passed. The [live run](results.json)
passed 43 HTTP and disconnect checks, including JSON and 406 responses after
warming the sample cache. The API snapshot and source fingerprints passed.

The validation-v5 run built all three binaries. Its initial source inventory
predated the sample route and cache edits. Both edits preceded compilation of
the sample. The sample-v8 inventory matches the final sample sources. Its
overlapping build detected changed inputs and was discarded. The final live
run used the verified validation-v5 executable with the expanded validator.
Compressed build records retain artifact hashes and hash large compiler output.
