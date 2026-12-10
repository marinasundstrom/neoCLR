# Bounded shared descriptor groups — 2026-12-10

The larger result-mapping graph exposed a generated-method limit after type
capacity was raised. Reflection queries share one result body for types with the
same shape/arguments/relationships. A group with thousands of identical shapes
could exceed the per-method instruction bound without a legal helper split point.

Shared identity groups now split into at most 512 tokens, repeating the common
result body and retaining every checked identity. The existing partitioner splits
only at complete subgroup boundaries, preserving empty-stack continuations,
selector checks and the final unknown-token/argument failure path. The instruction
bound remains unchanged. This adds small repeated result bodies and helper calls;
no performance improvement is claimed. Extremely large individual result bodies
remain subject to the existing checked bound.

The independent `shared_shape_groups_cross_method_bound_without_losing_tokens`
fixture uses 2,200 equivalent class shapes. It reproduces the old error, then
verifies generated method bounds and interpreted dispatch across subgroup/helper
boundaries. The focused open-query suite also covers opposite shapes, invalid
selectors/arguments, generic identities and existing helper dispatch. See
[before](before.log) and [after](after.log). Native Web execution is a separate gate.

This restores ordinary .NET-like reflection-query behavior without changing type
identity or query semantics. NeoCLR codegen owns the correction; stable Raven main,
Runtime Contract settings, temporary CLI encoding and native metadata are unchanged.
No new bridge representation or replacement is required.
