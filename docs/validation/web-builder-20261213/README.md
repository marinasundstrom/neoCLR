# Endpoint builder validation — 2026-12-13

Native macOS ARM64 validation used the [route version setup](../web-version-20261212/README.md)
with stable Raven main and the release code generator. Sample builds used an isolated source copy so the versioning checks could
complete independently. Checked those sources against the final files.
The initial framework run rejected a duplicate test ID. Rebuilt the
framework tests from the main checkout with the unique web.endpoint-metadata
ID. The sample manifests include the earlier test ID in Tests.rvn, which
neither sample project compiles.
See [build fingerprints](results.json).

The native and interpreter [listings](endpoints.log) agreed on 22 routes,
with ReadItemV2 on just the version 2 GET. Interpreter coverage is limited
to registration and listing. The [61 native HTTP checks](responses.json)
and [four sample tests](sample-tests.log) passed. RavenDoc rendered the
builder and its four methods. The snapshot fingerprint check passed.

The [framework test run](tests.log) passed 22 of 23. Builder tests cover
duplicate and blank names, renaming, independent snapshots, copied tags,
atomic failure, request inspection and frozen registration. The separate
HTTP consumer reported the same text request timeout as the previous slice.
A [minimal environment retry](retry.log) reproduced that failure.
