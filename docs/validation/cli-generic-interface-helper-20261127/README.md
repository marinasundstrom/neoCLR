# Generic interface helper import qualification — 2026-11-27

The preceding static-helper implementation already supports a nongeneric static method
on an invariant generic interface. The extended metadata API authors Reader<T>.Answer(T)
returning its argument, imports that definition, constructs the owner with Int32 and
calls it with 42. .NET and both neoCLR engines return 42. Exact snapshots and malformed
instance-body rejection pass; the existing nongeneric control also passes. No additional
reader/writer/runtime change is needed. The generic fixture also writes and reads the
provider in the existing native format, preserving its static helper identity.

The source provider in this directory is a deliberately failing Raven probe, not a
published working sample. Both Native and ExtendedCli stop with NEOMETA001 before
writing the provider. The consumer cannot therefore be qualified through Raven yet.
The inspected SourceInterfacePlan.TryCreate requires type.Arity == 0 in AllowsStaticBody
and the nonabstract-method condition. These are compiler admission checks. Do not change
valid metadata to bypass them, and do not claim that removing the checks alone fixes all
downstream behavior. Compiler changes retain the agreed integration ownership.

Reproduce from the checkout root with the installed dotnet SDK on PATH:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-interface-helper target/cli-generic-interface-helper-20261127/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-static-interface-helper target/cli-generic-interface-helper-20261127/nongeneric
python3 docs/validation/cli-generic-interface-helper-20261127/run-authored.py
python3 docs/validation/cli-generic-interface-helper-20261127/probe-compiler.py
```

The compiler probe expects exit 1 in each mode, recording actual commands and diagnostics;
its successful script exit is not a successful compilation. Runners use checkout-specific
SDK, core, seed, driver and JIT host paths. Results/hashes identify the tested artifacts.
This scope does not qualify method-generic helpers, variant owners or full libraries.
No API signature changed, no Rust rebuild was needed, and the format-default and final
handoff gates remain open.
