# Full-library checkpoint after operation persistence — 2026-11-27

Rebuilt the complete source sets for Configuration, DI, Logging and Options with the
current metadata bridge after checked arithmetic/conversions, constrained calls,
tuple stores and pointer casts were implemented. All four compiler processes exit 1
before metadata writing. No library DLL is produced in this isolated checkpoint.
The complete-library gate remains unfulfilled; operation inventory closure does not
establish readiness or authorize switching format defaults.

| Library | First error in this run |
| --- | --- |
| Neo.Configuration | MemoryConfiguration.rvn:27: unsupported BoundMemberAccessExpression at Count |
| Neo.DependencyInjection | Services.rvn:105: unsupported BoundMemberAccessExpression |
| Neo.Logging | SyncFileLoggerProvider.rvn:79: unsupported virtual generic BeginScope<TState> invocation |
| Neo.Options | DefaultOptions.rvn:45: unsupported symbol-only callable contract for virtual HashMap.Find |

The Logging location differs from the previous checkpoint; this is not evidence that
its earlier failure was fixed. Exact logs, commands, exit codes, timings and artifact
hashes are retained. `run.py` records compiler failures and does not itself fail when
a library fails; inspect results.json rather than treating runner exit 0 as success.
Reproduce from the repository root with
`python3 docs/validation/cli-library-operations-20261127/run.py`.

Current Raven source still reports `NativeMethodSymbol.IsFinal => false` in
`src/Raven.CodeAnalysis.NeoClr/NativeAssemblySymbol.cs`. The previous property-import
diagnosis established the mismatch with the valid CLI final/virtual flags. Preserve
those flags and the library source; compiler discrepancies retain the author's
requested integration ownership. No compiler-source modification, format-default
change or handoff is made by this checkpoint.

## Remaining metadata limits

The operation inventory counts direct writer cases only. Source inspection confirms
that GenericParamConstraint persistence still admits a single local nominal bound:
the writer rejects imported method bounds and the Rust table reader requires a local
TypeDef target and strictly increasing owners. Existing native APIs admit external
interface bounds. Imported nominal constraints are therefore a concrete next metadata
family to qualify with an authored/Raven provider-consumer case, without changing the
language's constraint semantics. This is an identified limitation, not newly tested
execution evidence or a completed fix. Structural/multiple bounds and other declaration
guards must also remain visible in the completion audit.

The overall goal still requires complete class-library compilation, real consumers in
both engines, default-format cleanup and the final integration handoff. The successful
bounded operation fixtures do not replace these gates.
