# Endpoint tag writes and descriptor snapshots

The [probe](Main.rvn) registers three context endpoints with zero, one and
four tags. It measures two public operations separately. The write workloads
call `WithTags` 32 times on the same endpoint, reusing the supplied array.
The read workload calls `WebApplication.GetEndpoints()` 32 times and checks
the tag counts on all three returned descriptors.

## Allocation results

The baseline is neoCLR `18f3f661e`. Both versions use the same guest assembly,
Raven-main compiler, runtime and dependencies. Only Neo.Web.dll changes.
Counts come from the interpreter's mark-sweep GC on macOS ARM64. The table
subtracts the setup-only process total for each version, then divides by 32.
A snapshot row covers all three endpoints.

| Operation | Baseline objects per call | Frozen objects per call |
| --- | ---: | ---: |
| WithTags, empty array | 2 | 1 |
| WithTags, one tag | 3 | 7 |
| WithTags, four tags | 3 | 7 |
| GetEndpoints, three endpoints | 30 | 19 |

Setting up the three endpoints and their initial tags allocated 1,017 objects
before and 1,025 after. The first snapshot saves 11 objects, recovering those
eight additional setup allocations. Across 32 snapshots the process totals
were 1,977 and 1,633. Workloads that repeatedly replace nonempty tags without
reading descriptors pay four additional allocations per replacement.

`WithTags` replaces a whole collection. A nonempty write copies the caller's
array into a FrozenList and validates each captured tag before publishing the
list. An empty write reuses the shared empty list. Each new descriptor takes
the current list by reference. Existing descriptors keep the previous list,
including its declaration order, duplicates and original whitespace. This
avoids building editable versions for an API that only supports replacement.

## Reproduction

Build [Native.rvnproj](Native.rvnproj) against the matching development bundle.
Run EndpointTags.dll with `neoclr run`, loading the bundle system image, object
root and modules. For the baseline substitute Neo.Web.dll built from the
revision above. Select `--execution interpreter --gc mark-sweep --gc-stats`.
Run each of `-- setup`, `-- clear`, `-- one`, `-- four` and `-- read` in a
fresh process, and read `GC: allocated` from stderr. These measurements count
guest heap objects. They do not measure bytes or latency.

Run `-- verify` on the updated library with the interpreter and JIT. It checks
shared identity between snapshots, isolation from source-array mutation,
unchanged tags on validation failure, and retention of older snapshots after
replacement and clearing.

Both engines passed the verification workload. The JIT emitted its existing
dynamic-member retention diagnostics for DI and dynamic dispatch.
