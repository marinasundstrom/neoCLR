# Compiler-facing method finality — 2026-12-02

Tracing the full-library admission failures found a missing public metadata view:
MethodInfo exposes IsVirtual and IsNewSlot but lacked IsFinal. The persisted flag
was already correct. Add a read-only IsFinal property from CLI Final (0x20), with
XML/API documentation. No writer, runtime, native layout or instruction change.

This follows .NET MethodBase.IsFinal; reuse the
[property import research](../cli-property-import-20261126/README.md).
The test compares extended-image introspection against actual .NET reflection,
checks final interface implementation versus ordinary/overridable methods and
abstract interface declarations, and retains finality through constructed owner
and generic method views. A production-core inspection verifies ArrayList<T>.Count
is virtual+final and Capacity is nonvirtual/nonfinal. It does not execute the core.

Validation: metadata tests build successfully, focused finality/core inspection
passes, complete C# metadata suite passes 204/204 (including the new regression),
and API snapshot validation passes. No Rust build/cache or website build needed.
The host C# API is documented in the manual metadata reference under its existing
explicit exclusion from the guest RavenDoc assembly.

Commands (with the installed .NET SDK on PATH):

```sh
dotnet build tools/metadata/NeoCLR.Metadata.Experimental.Tests --no-restore -v quiet
dotnet tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll --method-finality target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll
dotnet tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll
python3 scripts/build-api-docs.py --check
```

## Remaining compiler work

Current NativeAssemblySymbol.cs still uses `IsFinal => false`. Projecting the new
view is necessary, but is not evidence that every full-library failure is fixed.
LinearMethodBody.SupportedInstanceCall already has an external-final path; its
generic-virtual admission must also be reviewed against Logging.BeginScope<TState>.
Int32Emitter's local Import function and its symbol-only contract guard must preserve final
implementations when admitting Options' HashMap.Find. Do not remove CLI final/virtual
flags or rewrite library source around missing compiler support.

Compiler-source ownership clarification remains pending from the author. No compiler
source is changed in this slice. Full-library compilation/execution, default-format
cleanup and the final handoff remain open. No unchanged full-library build was
rerun merely to rediscover the recorded failures.
