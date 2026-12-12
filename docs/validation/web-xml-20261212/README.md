# Opt-in XML output — 2026-12-12

Native macOS ARM64 validation used the stable Raven main compiler baseline
`544e0ed8a0f142596aad375d36778e46787817e0`. Rebuild System.Data with
`scripts/prepare-json-foundation-bundle.py`, then use
`scripts/validate-neo-web.py --mode native` with that bundle, the release
code generator and separate output directories for tests, sample and sample-tests.
Local compilation timeouts were extended to 2,400 seconds per build and 2,100
seconds per build command. The API renderer and snapshot check passed.

An initial attempt to check arbitrary payload mappings caused a native base-type
metadata fault. The revised formatter checks explicit object tokens at construction
and only compares types during selection. [All 18 framework tests](tests.log) passed. The XML test uses a retained
XmlMessage, verifies escaped Unicode text, and negotiates a JSON DOM payload
without reflecting on it. It also checks opt-in isolation, explicit media types,
quality preferences, UTF-8, Vary and sanitized serialization failure.

The two sample projects share a compiler output directory. Their first overlapping
build invalidated the sample dependency hash. The final builds ran sequentially.
The [four sample tests](sample-tests.log) passed. The first live run of the final
sample lost its connection during cache checks with a 60-second lifetime.
Reusing the same executable with the validation script's sample function and
a 180-second lifetime completed [44 checks](responses.json), including disconnect,
followed by clean shutdown and file logging checks. The live checks cover
application/xml for /number and /items/42, the JSON default, wildcard exclusion,
unsupported formats and malformed Accept. The [build fingerprints](results.json)
identify the tested binaries. No input formatter, JIT or cross-platform claim.
