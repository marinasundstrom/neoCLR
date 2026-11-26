# Constructed generic interface dispatch — 2026-11-27

This qualification exercises the preceding constructed-method implementation with
interface dispatch. No persistence encoding or runtime semantic changes were needed.
The authored provider declares IBox<T>.Pick<U>(T,U)->T and Choose<U>(T,U)->U, implemented
by Box<T>. A generic factory returns IBox<T>. Consumer forwarders independently bind
owner A and method B; Int32/Double callers detect scope capture or reversed substitution.
A local constructed interface implementation and imported null receiver are also tested.

The raw checks require four TypeSpec-owned MemberRef instantiations, including two
MethodSpec blobs carrying caller MVAR1. Calls use ordinary callvirt (0x6f). The public
snapshot round-trips exactly. The fixture separately ignores the global Create MemberRef
when inspecting ordinary CLI Parent handles: its existing extended AssemblyRef owner
cannot be interpreted by System.Reflection.Metadata's standard MemberRefParent decoder.
This is an existing module-function extension, not a change introduced by this slice.

Missing MethodSpec and incorrect method arity are negative runtime controls; incorrect
arity is also rejected by the C# reader. Raven forwards through IBox<T>.Pick<U> with the
same language semantics and uses the generic provider factory.

Authored Pick, Choose and Local, and Raven ConstructedGenericInterfaces.Main, return42
in both engines. Null fails with NullReference in both engines. C# snapshot/raw checks,
malformed-instantiation controls and the API snapshot check pass. Existing dead-code
warnings remain. Raven compilation uses the saved
full production core project and explicit Runtime Contract. Execution fixtures use the
selected minimal System.Runtime1 core with the provider; this does not qualify all full
class-library APIs. No Raven compiler source, Runtime Contract configuration, extension
tag or default output change. Imported generic value receivers and further constraint/
signature combinations remain migration work.

## Reproduction

Use the repository SDK environment, matching metadata DLL/PDB in Raven's driver, and
CARGO_INCREMENTAL=0. Refresh executable fixtures from generated output before Rust tests.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-constructed-generic-interfaces target/cli-constructed-generic-interfaces-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-constructed-generic-interfaces-20261127/RavenConstructedInterfaces.rvnproj
cargo test --test cli_nominal_extended constructed_generic_interface_dispatch
cargo test -p neoclr-codegen --test linking constructed_generic_interface_dispatch
python3 scripts/build-api-docs.py --check
```

Full-library execution, remaining metadata combinations, default-format simplification
and final integration handoff remain open.
