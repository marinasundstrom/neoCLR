# Native type capacity for result mapping — 2026-12-10

The Neo.Web result-mapping consumer rejected with `specialized type count exceeds
2048`. Its previously qualified predecessor used 1,721 specialized types. Standard
outcome adapters, DI selection and JSON output extend the selected graph. This is
a capacity limit, not a change to HTTP semantics or a bootstrap compiler dependency.

The native code generator and collector now agree on 4,096 closed type shapes;
input inventory remains bounded at twice that count. Function, clone, object-lane
and layout-lane limits are unchanged. The collector header change raises validation
bounds; it does not allocate every possible type slot for every object. Larger
accepted images may have greater compilation/metadata costs; no performance gain
is claimed. .NET does not impose this small experimental image bound; it remains a
neoCLR implementation limit, not a new type-system rule.

Independent codegen tests check the compiler/collector agreement, acceptance at
4,096 nongeneric dependency shapes, rejection at 4,097, and the corresponding
closed generic expansion bound before selection. See the checked-in logs. The
full Web consumer is qualified separately after this prerequisite. Stable Raven
main source and Runtime Contract settings are unchanged. No CLI representation,
metadata encoding or native replacement contract changes.
