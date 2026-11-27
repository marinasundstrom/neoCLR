# Extended constrained calls — 2026-11-27

## Constrained interface-call persistence (2026-11-27)

Existing `CallConstrained` authoring now persists as standard `constrained.` (FE16)
with a TypeDef/TypeRef/TypeSpec operand, followed by static `call` or instance
`callvirt`. Constructed targets retain MemberRef composition. The CIL reader exposes
an atomic `Operation::ConstrainedCall { implementing_type, method, instance }` and
rejects truncation, nil/wrong token categories, separated prefixes and branches into
the call interior. Nominal loading checks target mode and stack operands, substitutes
owner-bound Self, and emits existing `CallSelf`; normal runtime verification enforces
interface conformance and bounded generic dispatch. No new extension flag or dispatch
policy is introduced. MethodSpec/TypeSpec representation and Runtime Contracts remain
unchanged. The legacy nonnominal CLI reader does not acquire nominal dispatch support.

Qualification covers local interface/value receiver mutation and copy independence,
static generic dispatch, and static owner-bound Self through a generic method. Ordinary
.NET executes the comparable nominal cases; Self retains neoCLR's existing extension.
Exact extended snapshots and interpreter/native backend execution pass. A Raven generic
consumer runs both value and reference implementations against full extended core in
interpreter and JIT. Compiler source and target defaults are unchanged.

This ports the existing explicit implementing-type interface contract; it does not
claim broader CLR Object-method/boxing fallbacks or qualify every imported/constructed
constraint combination. Existing writer/declaration limits remain gaps for subsequent
migration. Pointer casts, tuple stores and full-library/default-format/handoff gates
remain open. Retired checked-array reserve stays retired.

## Validation

The focused metadata generator executes nominal mutation/copy and static generic
controls on .NET, then checks all four extended snapshots. The Self case is neoCLR-only.
Four authored fixtures return 42 in interpreter and macOS ARM64 native backend tests.
The focused nominal run also rechecks four generic-boxing regressions. All 30 CIL tests
pass; a separate malformed instance/static target test checks nominal loading.
Raven Consumer returns 42 in interpreter and JIT with both struct and class receivers.
No performance or 32-bit backend claim is made.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-constrained target/cli-constrained-20261127/authored
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended --test cil constrained
CARGO_INCREMENTAL=0 cargo test --test cil
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking extended_constrained_calls
python3 docs/validation/cli-constrained-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Build the runtime/codegen binaries and sync matching metadata DLL/PDB into the Raven
driver first. The runner records checkout-specific core/seed/JIT paths and artifact
hashes. Fixture regeneration copies all four generated DLLs together. An initial Self
fixture accidentally read a private field from Main; its field is now public, and
both engine checks were rerun. No access-check behavior was changed.

Existing [Self research](../../self-types.md), including its .NET constrained-prefix
comparison, supplies the semantic basis. Nullable-reference metadata and failure
semantics are unchanged. No broader constrained target category is inferred from this
bounded qualification.
