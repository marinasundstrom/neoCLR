# Route version validation — 2026-12-12 to 2026-12-13

Native macOS ARM64, stable Raven main compiler baseline
`544e0ed8a0f142596aad375d36778e46787817e0`, release code generator and
the [same input bundle as route groups](../web-groups-20261212/README.md).
Ran scripts/validate-neo-web.py in native mode with separate component
outputs and local timeout allowances of 4,800 seconds per build and
3,600 per command. See the [build fingerprints](results.json).

The [framework run](tests.log) passed 21 of 22, including disjoint versions,
conflicting slots, registration failures, inherited constraints and the
unconstrained parent. The existing HTTP consumer timed out on a text
request, including on a [minimal environment retry](retry.log). This
also occurred in the preceding route group slice.

WebDemo initially exceeded the native 64 KiB frame limit. Splitting route
registration into helpers allowed the same code generator to build it.
Framework test sources and library sources stayed unchanged during this
sample edit. The framework build's input manifest includes the earlier
sample source. Both sample builds use the final source.

Native and interpreter [listings](endpoints.log) agreed on 22 endpoints.
The [61 live checks](responses.json) include decoding %32, selecting
different GET handlers, binding the version, a POST available only for
version 2, Allow restricted to GET for version 1 and an unknown version
reaching the terminal callback before integer binding. Interpreter coverage
is limited to registration and listing. The API snapshot check passed.
All [four sample tests](sample-tests.log) passed.
