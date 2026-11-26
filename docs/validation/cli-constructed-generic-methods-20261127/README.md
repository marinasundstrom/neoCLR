# Generic methods on constructed owners — 2026-11-27

The writer previously rejected nonempty method arguments on ConstructedMethodReference.
It now emits a MethodSpec naming the existing TypeSpec-owned MemberRef. MemberRef
signatures retain declaration VAR and MVAR; MethodSpec arguments remain caller-scoped.
Both C# inspection paths (local/imported owner) and runtime decoding admit the shape.
No new extension bit or opcode is introduced; this follows ordinary CLI GENERICINST,
MemberRef and MethodSpec composition. Public generic instance import admission extends
to constructed reference owners while preserving the existing slot/access restrictions.

## Scope preservation

Applying owner substitution and then method substitution would capture a caller MVAR
inserted through the owner argument. The runtime retains raw generic member signatures
and owner arguments until call resolution, then substitutes VAR/MVAR simultaneously.
Existing nongeneric constructed calls retain their established substitution path.
Provider identity and substituted return contracts are still checked during resolution.

The fixture calls Box<A>.Pick<B>(A,B)->A and Box<A>.Choose<B>(A,B)->B with A=Int32 and
B=Double. It also calls imported Box<A>.Echo<B> on an instance and local Local<A>.Pick<B>.
All four use forwarded open parameters; raw checks require TypeSpec-owned MemberRefs and
MethodSpec argument MVAR1. Snapshots round-trip exactly. Missing MethodSpec and incorrect
arity reject in runtime decoding; incorrect arity also rejects in the C# reader.
Raven's sample forwards the static Box<T>.Pick<U> call using unchanged source semantics.

All four authored entries and Raven ConstructedGenericMethods.Main return42 in both
engines. Five generic-method interpreter tests pass, including structural arguments and
malformed metadata. Five imported-generic interpreter regressions also pass. The API snapshot check passes; existing dead-code warnings remain.
Raven compilation uses the
saved full production core and Runtime Contract; execution fixtures use the selected
minimal System.Runtime1 core. No full-library qualification is inferred. Generic interface
owners use the same persistence path but are not independently qualified by this fixture;
imported generic value receivers and further signature/constraint combinations remain
separate coverage gaps.

## Reproduction

Use the repository SDK environment and CARGO_INCREMENTAL=0. Copy matching metadata
DLL/PDB into Raven's driver directory and refresh executable fixtures from generated output.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-constructed-generic-methods target/cli-constructed-generic-methods-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-constructed-generic-methods-20261127/RavenConstructedMethods.rvnproj
cargo test --test cli_nominal_extended constructed_generic_method_scopes
cargo test -p neoclr-codegen --test linking constructed_generic_method_scopes
cargo test --test cli_nominal_extended generic_method
cargo test --test cli_nominal_extended imported_generic_
python3 scripts/build-api-docs.py --check
```

No compiler source, Runtime Contract settings or default output changes. Full-library
execution, remaining migration gaps, default-format simplification and final integration
handoff remain open.
