# Structural Value transport — 2026-11-14

Development qualification for the author-selected runtime transport slice. This
retains implicit object references and does not redesign ValueType ancestry or
migrate the existing Object-based Introspection/Reflection execution APIs.

## Contract

System.Runtime.Value replaces the System.Value declaration. The primitive IL name
Value remains; legacy textual System.Value signature aliases still parse, but
source ownership and native definitions must use the new name. Rebuild consumers
with the matching compiler and library cohort. Public members are From<T>, Type,
Is<T>, TryGet<T>; Raven additionally lowers explicit extraction casts. Identity
casts from Value to Value stay identity operations; explicit From<Value> nests.

Packing preserves the declared structural shape/reference view and nominal
identity. Extraction requires exact represented identity, rather than selecting a
union alternative or downcasting a reference. Typed null remains a payload.
Default Value represents unit/Void, permitting inactive Optional<Value> storage.
Unsupported structural base-type queries remain runtime faults; native token retention
does not execute those queries eagerly. Native composite snapshots are immutable, privately allocated and traced through
the existing managed record-snapshot service. No public box identity or stable
storage ABI is promised. The sample and collection stress check retain object
identity while extracted value copies remain independent.

Compared with .NET's Object-based boxing/reflection boundary, this carrier admits
structural shapes without imposing Object ancestry. That deliberate divergence
costs explicit packing and a separate exact-extraction contract. It is not dynamic
binding or an implicit universal application type. Existing design comparisons are
recorded in the development timeline and API contract.

## Validation

See the captured reports (trailing whitespace normalized) beside this file and `artifacts.json` for exact artifact
hashes. The initial runtime invocation passed erased-input (6), generic-constraint
(10) and generic-method (7) checks, then exposed two old tests that rejected the
new unit default. Their expectations were corrected; the subsequent run passes
managed initialization (9), structural compositions (73), and value storage (10).
The native erased suite passes 9 checks; its default test was then extended to
exercise Value generic arguments and fields and rerun successfully. The 9 native
type-query checks and GC stress check pass. Raven's target-profile filter passes
21 checks. Both metadata groups, native API audit, source/reference snapshot check,
and 4 API snapshot tooling tests pass. The sample checks both engines and
expected exact-type rejection. Focused runtime checks cover structural transport,
erased inputs, generic methods/constraints and managed initialization. Native
checks cover primitive regression, unit defaults and repeated collection while
nested snapshots retain copied records and their referenced objects. Metadata
checks cover packing and canonical primitive member ownership; Raven target-profile
checks reject application namesakes and preserve the ordinary .NET boundary.

The library cohort is rebuilt with the modified native compiler. Native API pages
are rendered from that cohort, pinned in api-docs/native-reference.zip and checked
with the API snapshot tooling. No unrelated website build or publication is claimed.

The packaged sample passes in native and interpreter execution, each printing
`Structural Value round-trips passed`. Both intentional exact-type extraction
failures exit 1 at the same source method/instruction. See `sample-report.json` and
`sample-build.json`. Compiler support is committed in Raven as `9b8d8f5a1`; binaries
retain their original development build label and exact hashes in the evidence.

## Remaining boundaries

- Reflection migration, mutation/ref-out and dynamic binding are future slices.
- Explicit intersection generic arguments remain a Raven overload-resolution gap;
  the executable consumer uses inferred Value.From(view).
- Borrowed payload lifetime extension and arbitrary unmanaged-pointer transport
  are not qualified. Existing native profile/layout restrictions remain.
- Legacy CLI bootstrap experiments have namespace spelling updates only; the
  qualified producer is the native compiler/library pipeline, not those experiments.
- Runtime ValueType ancestry redesign remains a recorded proposal.
