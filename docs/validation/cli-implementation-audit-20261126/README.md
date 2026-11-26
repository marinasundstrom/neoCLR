# Implementation-library checkpoint — 2026-11-26

After all five foundation abstraction libraries emitted extended CLI, this audit compiled
complete source sets for four implementation libraries against the full extended core
and their emitted abstraction dependencies. Each generated isolated project retained
NeoCLR target/metadata selection, ExtendedCli output and the production Runtime Contract.
Explicit Reference HintPaths select the exact dependency files; no source or compiler
semantics were changed. The saved runner recreates projects and records commands/results.

## Observed blockers

| Project | First observed failing operation | Compiler diagnostic |
| --- | --- | --- |
| Neo.Configuration | ConfigurationKeys.Add, ArrayList<string>.Count | NEOMETA001 BoundMemberAccessExpression |
| Neo.DependencyInjection | Services.Build, registrations.Count | NEOMETA001 BoundMemberAccessExpression |
| Neo.Logging | ConsoleLogger.BeginScope<TState>, imported NullLogger.BeginScope | NEOMETA001 unsupported invocation |
| Neo.Options | DefaultOptionsManager<T>.Get, HashMap<string,T>.Find | NEOMETA001 symbol-only callable admission |

These failures precede metadata writing. They do not prove that subsequent persistence,
loading or execution would succeed. Localization implementation also depends on
System.Data, whose known Count projection discrepancy remains; it was not redundantly
built against an unavailable extended dependency. No complete implementation-library
build or consumer execution is claimed by this audit.

## Metadata and compiler distinction

The public metadata inspection probe prints the actual flags:
ArrayList<T>.get_Count is0x9e6; HashMap<K,V>.Find and NullLogger.BeginScope<TState>
are0x1e6. All are final virtual methods, consistent with CLI interface implementation
encoding. ArrayList<T>.Find is0x86 and nonvirtual, a useful distinguishing control.

Raven `src/Raven.CodeAnalysis.NeoClr/NativeAssemblySymbol.cs` currently implements
NativeMethodSymbol.IsFinal as false. Its portable LinearMethodBody.SupportedInstanceCall
has a path for imported final methods; SourceCallablePlan.IsClassVirtualSlot restricts
ordinary slots to method arity0. These findings extend the existing Count/Dispose
projection diagnosis. They are evidence of compiler admission discrepancies, not proof
that fixing one predicate resolves every later library failure. Preserve correct CLI
flags and the agreed compiler-integration ownership; no compiler source is modified.

A separate authored probe bypasses Raven lowering and establishes two metadata gaps:

1. ImportReference rejects a generic interface method with `unsupported imported
   instance method contract`. Its current general import gate rejects nonzero generic
   arity on instance methods; local generic interface invocation is already qualified.
2. The API accepts an imported generic global Forward<T>, and consumer instantiation
   and call authoring succeed. Extended writing rejects it with `generic call requires
   local method without constructed owner`.

The next metadata work is imported generic call admission/persistence using standard
MemberRef-owned MethodSpec, with explicit dependency resolution and existing generic
scope/dispatch semantics. Local MethodDef-owned MethodSpec is not sufficient for imports.
This is a migration prerequisite, not authorization for unrelated compiler redesign.

## Reproduction and scope

Run `python3 docs/validation/cli-implementation-audit-20261126/run-audit.py` from the
repository root after producing the documented abstraction artifacts. It uses the
matching Raven driver and full-core target paths from preceding receipts, with at most
two compiler processes at once. The saved results include exact commands and exit codes.

Build Program.cs in a net10.0 console project referencing
`tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj`.
Pass the full extended System.Runtime, emitted Neo.Logging.Abstractions and
`tests/fixtures/cli-generic-virtual/GenericVirtual.dll`, in that order. The probe catches
its expected admission failures so they can be read independently of the compiler logs.
Hashes record all input artifacts; no runtime test is claimed for rejected programs.

Full implementation/dependent-library builds, executable consumers, remaining feature
inventory, default-format simplification and final integration handoff remain open.
No public API or website capability changes in this diagnostic slice.
