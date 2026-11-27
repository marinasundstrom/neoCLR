# Nominal value union persistence (2026-11-27)

Baseline: Raven Payload<int> | int compiles in Native format and returns 42 in
interpreter and JIT. ExtendedCli originally fails NEOMETA003 because its writer
admits only closed nominal references. Exact baseline commands/results and source
are retained here.

## Mapping and linking

The C# reader/writer now admit closed nominal value alternatives inside unions,
using standard VALUETYPE/GENERICINST signatures within the existing union TypeSpec.
Local declarations, scoped imports and exact generic arguments keep their nominal
identity. No new tag, opcode, feature bit, carrier or runtime representation is added.
Ordinary CLI has no structural union type: the union extension is neoCLR-specific;
its nominal value signatures and ValueType ancestry follow the existing CLI mapping.
Intersections and structural method bounds remain reference-only.

The first extended execution exposed a linking-order error. Union validation reached
a constructed struct while its System.ValueType base remained scoped in the context.
The linker now prepares base/interface scope bindings before normalizing signatures
against that context. It keeps the caller's context immutable and clones it only when
ancestry bindings change. Constituent validation still precedes union normalization;
it does not erase ancestry or suppress invalid ownership checks. A regression changes
the base's assembly owner and confirms rejection.

## Validation

- Host metadata tests cover local/imported structs, closed generic values and enum
  signatures, exact snapshots, forwarding imports and unchanged intersection/bound rejection.
- The Raven local sample covers an ordinary struct, Payload<int>/Payload<long>,
  union local/argument/return flow, wrong-construction patterns and field extraction.
- A separately compiled provider/importer exercises the actual cross-assembly union
  signature and constructed property imports. Local and importing consumers return 42
  in both Native/ExtendedCli and interpreter/JIT: eight neoCLR executions.
- The same local Raven source compiles and returns 42 on .NET.
- Rust's fixture regression and all 21 constructed-type tests pass; the explicit
  primitive-owner scope unit test also passes. The fixture test includes bad-base ownership.
- API reference fingerprint validation passes.

The runner records 17 successful command outcomes and dependency/executable hashes:
`python3 docs/validation/cli-value-unions-20261127/run.py`. It uses the explicit Runtime
Contract, synchronizes the bridge beside Raven, and selects the matching native or
extended full core. Existing cores and JIT host are previously qualified development
artifacts. Native and .NET compilation need the matching compiler build; no compiler
source, default-format, nullable-reference or language-semantics change is made.

Enum signature persistence does not qualify enum-union execution: the existing runtime
composition validator admits record/interface nominal constituents. That restriction
is not changed here. Broader open/value profiles and full-library/default-format/handoff
gates remain separate qualifications. The Object/ValueType hierarchy is preserved.
