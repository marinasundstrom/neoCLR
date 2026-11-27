# Cross-assembly class-base migration gap — 2026-11-27

The existing external-class-base contract is not yet portable through extended CLI.
A Raven provider declares an open Base with private Int32 storage, a constructor and
Read(). A separate consumer derives from it, chains its constructor, calls inherited
Read() and returns 42. Raven's `open` modifier is required for cross-assembly inheritance;
the final probe uses it in both formats.

## Observed results

- Native provider and consumer compile. The consumer returns 42 in both interpreter
  and JIT execution, using the full Native System.Runtime.
- ExtendedCli provider compiles against full extended core. Its consumer fails with
  NEOMETA003 at the writer's supported-nominal-profile check for Derived. This is
  a metadata persistence rejection, not the earlier compiler Count/finality issue.
- Existing `--external-class-base` C# controls pass .NET constructor chaining,
  inherited storage, virtual/abstract overrides and scoped base identity. They also
  reject missing/double base construction and prohibited base instantiation.
  These controls establish existing behavior; they do not qualify extended CLI.

`results.json` and `execution.json` retain commands and exit codes. Logs retain actual
diagnostics; `hashes.json` identifies compiler, cores, runtime and generated assemblies.
No runtime or compiler behavior was changed for this audit.

## Next implementation slice

Use the ordinary ECMA TypeDef.Extends -> TypeRef -> AssemblyRef encoding for a
nongeneric imported class base. Preserve existing object/value classification,
constructor chaining, dependency ownership and inherited field layout. No extension
flag or invented nominal wrapper is needed for this ordinary CLI relationship.

The writer currently admits only external Object/Attribute bases. Its fallback also
constructs a core-nominal reference rather than persisting arbitrary imported base
identity, so removing the admission check alone is incorrect. The C# reader restricts
TypeRef parents to core foundations. The Rust reader rejects other scoped base names,
and its inherited-field prefix calculation only walks local definitions. All these
layers need coordinated support using validated dependency facts, with exact provider
resolution and rejection of sealed/interface/value/missing bases. Do not copy inherited
fields into the derived TypeDef or infer layout from names.

Qualify a real provider-owned field, base constructor, local derived field, inherited
call and virtual override in both engines, plus .NET controls and exact metadata
round-trip. Keep constructed external bases as an explicitly tracked follow-up until
VAR substitution and layout are separately verified; the existing Native API already
supports them. Compiler ownership, Runtime Contracts and default-format gates stay
unchanged. This audit does not mark the full goal complete or trigger handoff.

## Reproduction

From the repository root:

```sh
python3 docs/validation/cli-external-base-audit-20261127/run.py
python3 docs/validation/cli-external-base-audit-20261127/execute.py
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --external-class-base
```

The scripts write isolated projects under target and use the local SDK/core/seed/JIT
paths shown in the records. Adjust those paths for another checkout. Expected compile
exit codes are 0, 0, 0, 1 in Native-provider/consumer then ExtendedCli-provider/consumer
order; both Native execution exits are 42. Extended execution is not claimed.
