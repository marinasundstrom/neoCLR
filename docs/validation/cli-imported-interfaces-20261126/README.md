# Imported interface dispatch — 2026-11-26

The extended writer previously rejected all direct interface-owned imports. Admit
nongeneric abstract instance contracts, retaining the existing import API's public
virtual/abstract contract validation. Concrete/static interface methods, abstract
class methods, direct generic owners and nested owners retain their previous gates.
No signature schema, runtime dispatch rule or Raven semantic change is introduced.

The encoding is ordinary CLI callvirt with a TypeRef-owned HASTHIS MemberRef. The
host test asserts `20 00 08` for Reader.Read (instance, zero explicit arguments,
Int32 result), preserves exact snapshot bytes and rejects authoring a direct call.
This follows the existing [callvirt contract](../cli-instance-20261121/README.md)
and native imported-interface behavior. The Rust reader also had a local-owner-only
callvirt gate. It now admits an imported reference owner only when the supplied
catalog resolved it as a reference type. Missing imports, value receivers, static
members and constructors do not qualify; actual signature/access/dispatch checks
remain with load-set binding and typed verification.

InterfaceProvider defines Reader, a Concrete implementation and CreateReader.
The authored and Raven consumers call Read through the imported interface; a separate
authored Null function invokes the same slot on a default/null interface value.
Engine checks verify result 42 and the NullReference fault respectively. An authored
ClassMain also calls the final virtual Read implementation through its concrete imported
class, covering the reference-class side of the reader admission change. All three
positive entry points return 42 in both engines; Null reports NullReference in both.
Authoring/snapshot/direct-call rejection and API documentation checks pass.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in Raven's driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-interfaces fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/InterfaceProvider.dll -o fresh/RavenInterfaceConsumer.dll samples/metadata-forwarding/imported-interfaces/Consumer.rvn
cargo test --test cli_nominal_extended imported_interface_dispatch
cargo test -p neoclr-codegen --test linking imported_interface_dispatch
python3 scripts/build-api-docs.py --check
```

Copy fresh fixtures before engine tests. Rust uses CARGO_INCREMENTAL=0. No compiler
source or Runtime Contract change. Generic imported interface dispatch, imported
interface conformance authoring, full dependent-library qualification and default
format selection remain separate gates. Compiler discrepancy ownership is unchanged.
No website build is needed for this host metadata admission change.
