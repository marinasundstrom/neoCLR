# Array backing and constructed members — 2026-11-26

The full source-core image revealed that constructed MemberRefs were matched against
the runtime owner representation rather than metadata declaration ownership. The
Array<T>.Create declaration collided with the legacy System.Array intrinsic mapping.
The extended format also omitted AssemblyBuilder.SetArrayBacking, already emitted by
Raven for its configured RuntimeIterationContract.

The new required #Nex feature 0x4000 appends a single TypeDef token after existing
optional relationship sections. Ordinary TypeDef, Field, MethodDef, MemberRef and
SZARRAY signatures remain authoritative. This is persistence of an existing runtime
contract, not new array semantics. Readers reject missing/invalid selection data and
invalid backing storage; older readers reject the new required feature.

Runtime decoding retains nominal owners for CLI declarations and resolves constructed
members against their declaring TypeDef. Generic scope uses the existing generic
argument helper. Explicitly selected array backing is distinct from the historical
fieldless intrinsic System.Array descriptor. Selection retains its one private T[]
field and ordinary Object base; allocation still uses newarr and array instructions.

Current validation: authored allocation helper passes CLR control and immutable
metadata readback. Raven source-core sample compiles with its explicit iteration
contract. Nine focused interpreter/array tests pass, including malformed designation
and public storage rejection. Both authored and Raven consumers pass native execution. The native collision with
bootstrap System.Array is resolved by a private name for the specialized backing,
preserving source origins and definition identities.
Full-library emission succeeds with the designation; runtime decoding advances to
comparison operand classification. Full-library execution/default-format gates remain open.

Commands with the repository SDK environments:
```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-array-members /tmp/array-backing-checked-20261126
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/array-members/ArrayMembers.rvnproj
cargo test --test cli_nominal_extended array_
cargo test -p neoclr-codegen --test linking cli_array_constructed
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-method-bounds-20261121/full-core/full-core.rvnproj
cargo run --bin neoclr -- disassemble target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll /tmp/full-core-backed-array-20261126.neoil
python3 scripts/build-api-docs.py --check
```
Copy matching metadata DLL/PDB into Raven's driver before emission; copy sample and
authored fixture outputs into tests/fixtures/cli-array-members before runtime tests.
API fingerprints pass. No compiler source changes; existing Runtime Contract selection
now persists through the extended writer.

Final focused regression results: nine array interpreter/decoder tests, eight
constructed-member interpreter tests and eight native array tests pass. API reference
fingerprints pass; the manual SetArrayBacking reference documents extended persistence.
No website build was required. The full-core emitted artifact still requires subsequent
runtime decoding/verification work; the comparison diagnostic is the next boundary.
