# Implementation-library re-audit — 2026-11-27

After generic global, nominal, constructed-owner and value-receiver imports and
constructed ldtoken were qualified, this audit rebuilt the four complete implementation
source sets against the full extended core and the previously emitted abstractions.
The saved runner recreates isolated projects with exact dependency paths and unchanged
Runtime Contract/NeoCLR/ExtendedCli settings. The matching current metadata library is
in Raven's driver. Compiler source is unchanged; binary hashes identify the tested inputs.

## Observed first failures

| Library | Location | Diagnostic |
| --- | --- | --- |
| Neo.Configuration | ConfigurationKeys.rvn:50, keys.Count | NEOMETA001 BoundMemberAccessExpression |
| Neo.DependencyInjection | Services.rvn:105, registrations.Count | NEOMETA001 BoundMemberAccessExpression |
| Neo.Logging | FileLoggerProvider.rvn:205, NullLogger.Instance.BeginScope<TState> | NEOMETA001 unsupported virtual generic invocation |
| Neo.Options | DefaultOptions.rvn:45, HashMap<string,T>.Find | NEOMETA001 supported symbol-only contract required |

Each command exits1 before metadata writing. Logging's first reported location moved
from ConsoleLogger to FileLoggerProvider since the previous audit; this observation does
not independently prove every preceding body is supported. Configuration's existing
obsolete SliceUtf8/unreachable warnings and Options' unreachable warning also remain.

Raven NativeMethodSymbol.IsFinal still returns false (NativeAssemblySymbol.cs:356).
SourceCallablePlan.IsClassVirtualSlot still requires method Arity0. These source facts
support the existing finality/call-admission diagnosis, not a claim that changing either
predicate fixes every library. Retain the correct CLI final/virtual flags and compiler
integration ownership. The recently qualified public metadata paths are no longer the
same blockers recorded by the November26 generic import probes.

## Next confirmed metadata gap

The saved public API probe declares Cell<T> in one assembly, imports Cell<Int32> into
another, and authors an Object -> Object isinst body. Authoring succeeds; extended
writing throws `extended imported constructed type tests are not yet supported`.
The writer already supports nongeneric imported value isinst, local constructed value
isinst, and imported constructed reference tests. The next bounded slice should map the
missing imported constructed value operand to ordinary TypeSpec, testing boxed identity,
null/mismatch and Raven behavior in both engines. Existing .NET comparison evidence is
in `cli-imported-boxes-20261121` and `cli-constructed-isinst-20261121`; preserve it.

This audit also corrects stale WriteExtendedCliAssembly XML remarks about floating
conversions, nested imports, receiver-bound callbacks/ldvirtftn, generic nominal imports
and imported interface relationships. These corrections describe implemented behavior;
no executable contract changes are made. API snapshot validation passes.

## Reproduction and limits

Run the saved runner from the neoCLR repository root with the repository .NET SDK
environment. Run `dotnet run --project target/cli-implementation-audit-20261127/probe`
after restoring the saved probe files there. Results/logs retain exact commands and
first diagnostics. No broad runtime suite or website build is needed for this audit.

Full implementation-library compilation/execution, remaining metadata combinations,
default-format simplification and final integration handoff remain open. No compiler
source, Runtime Contract settings or format defaults changed. This is a checkpoint,
not completion of the migration goal.
