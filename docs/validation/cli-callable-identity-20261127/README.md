# Callable equality in native codegen (2026-11-27)

The preceding function-cast slice exposed native codegen rejecting ReferenceEqual
with callable operands. The initial `Identity.neoil` probe returned 42 in the
interpreter but failed JIT compilation with `identity requires managed references`.
The codegen test then exposed a second guard rejecting the existing native Equal
operation on callable values. Both are backend gaps, not new equality semantics.

[The function contract](../../function-types.md#structural-replacement-contract--2026-09-28)
distinguishes reference identity from value equality. A copied binding keeps its
identity; a separate binding has its own identity. Matching shape, closed target and
retained receiver determine value equality. This is comparable to .NET's distinction
between [Object.ReferenceEquals](https://learn.microsoft.com/en-us/dotnet/api/system.object.referenceequals?view=net-10.0)
and [Delegate.Equals](https://learn.microsoft.com/en-us/dotnet/api/system.delegate.equals?view=net-10.0),
while neoCLR retains structural function types and single-target bindings rather than
nominal delegate types and invocation lists. These are existing differences.

## Implementation

The native profile now admits Callable operands for ReferenceEqual, which compares
the existing managed descriptor addresses. Equal accepts matching callable shapes
and compares their closed target indexes and receiver addresses. Pointer equality
handles identical descriptors (including two nulls); an unmatched null returns false
before descriptor memory is read. Descriptor layout, allocation, captures, GC roots,
metadata signatures and runtime instructions are unchanged. This qualifies the
existing bounded managed callable codegen profile, not new foreign binding shapes.

## Validation

- `callable_equality_distinguishes_identity_targets_receivers_and_nulls` verifies
  the runtime fixture in the interpreter and compiles it through native codegen.
- The same fixture executes in both engines against the full core. It covers copied
  binding identity, distinct binding identity, equal static targets, distinct methods,
  matching/different closed generic targets, matching/different class receivers,
  different methods on one receiver, and nulls for both equality operations.
- Raven's `Object.ReferenceEquals` sample compiles in Native and ExtendedCli and
  returns 42 in both engines. A .NET build of the same source also returns 42.
- The separate `ValueEquality.rvn` probe compiles and returns 42 on .NET, but both
  neoCLR output modes reject its direct function `!=` expression with NEOMETA001
  before persistence. This compiler-admission gap remains assigned to integration.

`run.py` records commands, exit codes and artifact hashes. Run from the repository
root with the matching compiler bridge, existing full cores and built Rust binaries:

```
python3 docs/validation/cli-callable-identity-20261127/run.py
```

The native fixture uses the runtime's Equal operation; it is not a claim that CLI
`ceq` on references performs callable value equality. Extended value-equality
persistence still needs independent qualification. Existing Runtime Contracts and
format defaults are unchanged. Full-platform/default-format/handoff gates remain open.
