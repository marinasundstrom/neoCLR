# Output formatter registry allocations

Neo.Web captures its output registrations once during Build. The comparison
below uses the same executable, runtime and modules, swapping only Neo.Web.dll
between the implementation at `20df2d780` and the frozen implementation.

The in-process server sends one or nine GET requests for an integer with
`Accept: application/*`. Each response must have status 200, the JSON subtype
and body `42`. The default registry has JSON and text. The extended registry
adds eight eligible application subtypes using the same JSON formatter. All
eight tie with JSON, so the content-type check also exercises registration order.

| Registry | Objects before, 1 / 9 responses | Objects after, 1 / 9 responses | Objects per additional response, before → after |
| --- | ---: | ---: | ---: |
| Default (2 formats) | 1,265 / 3,417 | 1,267 / 3,387 | 269 → 265 |
| Extended (10 formats) | 1,421 / 3,717 | 1,423 / 3,671 | 287 → 281 |

Counts are interpreter guest heap objects across the full process. Subtracting
the one-response total from the nine-response total and dividing by eight
excludes setup and the first request. For one response the frozen version costs
two extra objects in either configuration. This experiment measures allocations;
it gives no byte count or latency estimate.

## Reproduction

Build [Native.rvnproj](Native.rvnproj) once with the Raven-main compiler and
a development bundle containing Neo.Web and System.Runtime with FrozenList.
Run the resulting FormatterRegistry.dll with `neoclr run`, loading the bundle
system image, object root and modules. For the baseline, substitute Neo.Web.dll
built from the revision above against the same bundle. Select
`--execution interpreter --gc mark-sweep --gc-stats --instructions 100000000`.
Run each of the following argument pairs in its own process and read
`GC: allocated` from stderr.

```text
-- default one
-- default nine
-- extended one
-- extended nine
```

The same probe runs on the JIT using the bundle's JIT host and code generator.
The Neo.Web formatting contract also covers pre-build snapshots, shared
post-build identity, registration order, scoped formatter lifetime, cancellation,
quality weights, charset constraints and rejected requests.

On 2026-12-20 the formatting contract passed on both the interpreter and JIT.
The JIT reported its existing dynamic-member retention warnings for DI and
request binding while compiling the test.

## Input registrations during OpenAPI generation

Build also freezes the input registrations. Request binding and OpenAPI see
the same registration order. Each OpenAPI document can reuse the built
sequence, while a snapshot obtained before Build remains independent of
later registrations.

The [versioned OpenAPI experiment](../route-parameter-names/README.md) ran
with the default JSON input registration on macOS ARM64. The same interpreter,
guest and modules ran in both cases, substituting only Neo.Web.dll. The
baseline bundle corresponds to neoCLR main at `26d0b23a6`. Counts include setup.

| Workload | Allocated objects before | After |
| --- | ---: | ---: |
| Register routes | 1,178 | 1,184 |
| Generate two documents | 1,819 | 1,817 |
| Generate eight documents | 3,559 | 3,533 |

Freezing costs six objects at setup and avoids four per generated document.
The v1 and v2 JSON matched the baseline byte for byte. The measured saving
applies to document generation. Request body binding already scanned its
registry directly.

The input formatting contract passed on the interpreter and JIT, including
pre-build isolation, post-build reuse, ordering, XML opt-in and scoped custom
readers. The focused JIT harness retained module custom attributes for its
FromBody handler, matching the Neo.Web test project's retention policy.
