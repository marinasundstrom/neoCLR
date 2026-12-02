# Imported explicit property slots — 2026-12-02

Qualifies the preceding imported MethodImpl implementation for property accessors
and two constructions of the same interface. Provider declares Counter<T>. Consumer
implements Counter<int>.Count as 17 and Counter<bool>.Count as 25 on one class.
Calling both through their interface views returns 42.

All four Native/ExtendedCli × interpreter/JIT executions return 42. The same separate
provider and consumer compile and return 42 on .NET. Snapshot inspection verifies
two properties, get_Count mappings with distinct Int32/Boolean owner arguments and
byte-exact extended roundtripping. All 12 recorded outcomes pass; commands, logs and
hashes accompany this receipt. Build of the metadata tests and API snapshot check
also pass. Runtime binaries from the preceding slice were reused; no Rust caches
were recreated.

No production, compiler-source, Runtime Contract, public API or format-default
change. This is regression/sample coverage for standard Property/MethodSemantics
plus MethodImpl/MemberRef mappings already implemented. Generic explicit *methods*
remain excluded by the existing native authoring contract, distinct from nongeneric
accessors on constructed interfaces. Expanding that contract is not part of this
persistence migration.

Reproduce with `python3 docs/validation/cli-imported-explicit-properties-20261202/run.py`.
The inspection command was added while the initial runner was active and invoked
separately afterward; results.json retains that actual ordering. The runner now
includes it automatically. Full-library, default-format and handoff gates remain open.
