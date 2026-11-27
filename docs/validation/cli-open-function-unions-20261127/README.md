# Generic function alternatives in unions (2026-11-27)

The prior [baseline](../cli-primitive-unions-20261127/baseline-results.json) compiled
`((T) -> T) | int` in Native format and rejected ExtendedCli writing as requiring
closed function alternatives. Its native consumer returned 42 in both engines.
This slice preserves that existing behavior through extended persistence.

Function alternatives now retain the enclosing method/declaring-type VAR/MVAR scope.
Ordinary CLI generic parameter element encodings nest inside the existing function
and union TypeSpec extensions. No new type definition, carrier, opcode, feature bit
or runtime representation is introduced. The C# reader/writer and Rust reader admit
scoped union TypeSpecs, while actual declarations/use sites retain scope validation.
Ordinary .NET has no structural union TypeSpec: the union/function tags remain neoCLR
extensions; their generic scope mechanics reuse CLI conventions.

Closed nominal constituents and structural method-bound restrictions are unchanged.
The C# reader explicitly checks nominal closure so admitting generic function
alternatives does not silently expand nominal union/intersection constituents.
Bare generic parameters are not newly admitted as union alternatives. Self and
nullability behavior, compiler source, Runtime Contracts and output defaults are unchanged.

## Validation

- Host authoring covers open union locals, castclass TypeSpecs and a specialized
  generic method call followed by callback invocation. Exact snapshots retain shape.
- Host and Rust readers reject an MVAR1 nested inside a function alternative when
  only T/MVAR0 is declared. The authoring API rejects an unscoped declaration.
- Rust contract tests cover the new open signature plus previous closed function cases.
- The constructed structural-bound host regression retains its closed-reference rules.
- The Raven sample covers method-generic and declaring-type-generic signatures.
- `run.py` requires Native/ExtendedCli execution of the Raven and authored consumers
  in both engines, plus a .NET execution of the same Raven source; it records exact
  commands, results and executable/dependency hashes.
- API documentation fingerprint validation.

Run from the repository root after building both runtime executables and the metadata
test tool: `python3 docs/validation/cli-open-function-unions-20261127/run.py`.
The runner synchronizes the metadata bridge beside Raven and uses the explicit
Runtime Contract and previously qualified full core/host artifacts. Native Raven
uses the native core; authored images without an explicit imported Object dependency
use the selected extended core in either format.

Full-library/default-format/handoff gates remain open; this does not qualify every
open structural composition or generic compiler construct.
