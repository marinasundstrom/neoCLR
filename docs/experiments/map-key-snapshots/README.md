# Collection reuse review, 2026-12-20

## HashMap keys during JSON serialization

[CollectionAdapters.MapKey and MapValue](../../../runtime/System.Data/src/System.Data/System/Data/Json/CollectionAdapters.rvn)
each read `map.Keys[index]` once per entry. Previously, a HashMap copied all its
keys on every read. Serializing n entries therefore copied 2n² key positions.
HashMap now builds a FrozenList lazily and returns the same snapshot until an
insertion invalidates it. Replacing a value or rejecting a duplicate preserves
the snapshot. Older snapshots remain valid. Consumers continue to see Sequence.

The [fixture](Main.rvn) builds 24 string/int entries, within the serializer's
31-entry limit. Each mode ran in a separate process on macOS ARM64. The same
compiled guest, runtime executable, JSON library and GC options were used
before and after. The baseline System.Runtime was built from b457095f1.

| Workload | Allocated objects before | After | Collections before → after |
| --- | ---: | ---: | ---: |
| Construct the map | 79 | 79 | 2 → 2 |
| Construct and perform the adapter's indexed key reads | 175 | 81 | 4 → 2 |
| Construct and serialize the map to JSON | 737 | 643 | 18 → 16 |

These are interpreter-managed object counts for the whole invocation. The JSON
output contained the same 24 keys and values, also checked on the managed JIT.
Peak objects reported during serialization rose from 92 to 98. Each map now has
one cache field and can retain one snapshot proportional to its key count.
Maps that never request Keys never allocate the snapshot. No latency or
throughput estimate follows from these counts.

To reproduce, build Native.rvnproj with NeoClrBundleRoot pointing to the matching
development bundle. Run its assembly with `neoclr run`, loading System.Runtime
and System.Data, and use `--execution interpreter --gc mark-sweep --gc-stats`.
Pass `-- build`, `-- read` and `-- json` separately. The collections sample
additionally checks key ordering, snapshot isolation and invalidation on insertion.

## Other sites reviewed

| Site | Opportunity and qualification needed |
| --- | --- |
| [Neo.Web formatter registrations](../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/HttpFormatting.rvn) | Registration closes at Build, yet output negotiation calls GetOutputFormats, which copies the registration list. This is the next FrozenList candidate. Preserve registration order for selection and measure allocations per negotiated response with default and extended registries. |
| [XML formatter type allowlist](../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/HttpFormatting.rvn) | XmlMappings.Supports scans configured TypeInfo values after its three scalar checks. FrozenSet could help larger allowlists. Verify that hashing agrees with TypeInfo.Equals, then compare startup cost and hit/miss costs at realistic sizes. |
| [Route parameter names](../../../runtime/System.Web/src/System.Web/System/Web/Http/Routes.rvn) | GetParameterNames filters segments into a new list for OpenAPI. A lazy FrozenList could pay off when several version documents describe the same routes. Measure repeated document generation before retaining another list on each route. |
| [Endpoint tags](../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/EndpointBuilder.rvn) | WithTags replaces a whole collection. ImmutableList could model retained editable versions if builders need branching. Today's array-backed immutable edits copy the whole list; repeatedly calling Append during construction has quadratic copying cost. |
| [Read-only HTTP headers](../../../runtime/System.Web/src/System.Web/System/Web/Http/ReadOnlyHttpHeaderCollection.rvn) | Repeated lookups by field name could benefit from a frozen name-to-values index. A plain FrozenSet loses values and multiplicity. A future FrozenMap with list values could supplement the existing ordered entries. Measure realistic header counts and lookups per request before paying index construction on every request. |
| [Options caches](../../../extensions/Neo.Options/src/Neo.Options/Neo/Options/DefaultOptions.rvn) | These maps populate on demand or change on reload. Freezing them after each insertion would introduce repeated rebuilding. Keep their mutable lookup tables. |

The measured JSON problem requires only FrozenList. The header index is a
candidate use for a missing FrozenMap; its benefit remains unmeasured.
