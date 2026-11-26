# Foundation-library checkpoint — 2026-11-26

After imported struct/interface invocation qualification, build five complete
foundation abstraction libraries against the qualified production extended
System.Runtime. Isolated projects retain the source globs, native Runtime Contract,
async library and target, explicitly selecting ExtendedCli and the qualified core.
Original source/project files are unchanged. Every build reaches metadata emission
but fails; none produces an assembly qualified for execution in either engine.

| Library | Current failure |
| --- | --- |
| Neo.Configuration.Abstractions | Imported interface relationship writer gate |
| Neo.DependencyInjection.Abstractions | Imported interface relationship writer gate |
| Neo.Logging.Abstractions | Imported interface relationship writer gate |
| Neo.Options.Abstractions | Imported interface relationship writer gate |
| Neo.Localization.Abstractions | Nested nominal signature import gate |

`ImportedBase.rvn` isolates the first failure to `interface Child : Disposable`.
The authoring API already represents imported base/implemented interfaces, but
ExtendedCliWriter's InterfaceImpl emission requires a local interface definition.
The C# and Rust readers likewise restrict these relationships to local definitions
or constructions. This differs from ordinary CLI TypeDefOrRef relationship encoding,
as documented in the existing interface inheritance design; it is a persistence gap,
not a Raven language restriction. Imported method invocation does not qualify
imported interface declaration relationships.

The next bounded implementation should emit ordinary TypeRef-owned imported
InterfaceImpl edges, preserve them in both readers and validate resolved interface
identity through the dependency catalog/linker. Existing generic TypeSpec ownership,
cycle/access/implementation checks and observable semantics must remain intact.
This is a plan, not implemented support. Rerun these source libraries afterwards;
one repaired gate does not establish complete-library readiness.

Localization's failure was opaque. The writer diagnostic now includes the assembly,
full imported type display, generic arity and nesting status. The unchanged guard
identifies a nested Some<T> import from System.Runtime, recorded in
localization-diagnostic.txt. Nested imported nominal signatures are a separate next
persistence gap. No metadata, runtime, compiler or Runtime Contract behavior changes
in this checkpoint except improved failure detail.

## Reproduction and limits

Use the matching metadata DLL/PDB in the Raven compiler directory and the repository
SDK environment. Run `dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll
neoclr --project <generated-project>`; results.json retains exact commands and exit
codes. The saved project files retain absolute source/core paths used by the audit;
recreate those target paths when reproducing in another checkout. The source-core
artifact and driver hashes are recorded in artifacts.json.

The minimal imported-base and Localization diagnostic probes fail intentionally with
NEOMETA003. There is no executable consumer to run in this slice. Prior engine evidence
for imported calls remains unchanged. Count/Dispose compiler discrepancies keep their
agreed integration ownership. Full class-library/default-format and final handoff gates
remain open. No public API signature or website capability is added.
