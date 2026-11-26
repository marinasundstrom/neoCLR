# Constructed imported interface dispatch — 2026-11-26

Qualify the existing constructed-interface MemberRef path after imported reference-owner
callvirt admission. Echoer<T>.Echo accepts and returns T. Concrete implements
Echoer<Int32>, and CreateEchoer returns that interface view to a separate consumer.
The authored and Raven consumers call Echo(42) through the imported constructed slot;
an authored GenericNull invokes the same slot on a null interface receiver.

The host assertion checks a TypeSpec parent and exact HASTHIS signature
`20 01 13 00 13 00`: one explicit VAR 0 parameter and VAR 0 result. The constructed
owner supplies Int32; the member retains the open definition signature. Exact
snapshot round-trip and the existing direct-interface-call rejection remain checked.
This follows the existing CLI generic-interface/member model, with no new opcode,
metadata extension, compiler source, runtime behavior or Runtime Contract change.
See [imported interface dispatch](../cli-imported-interfaces-20261126/README.md).

The extended fixture retains nongeneric interface dispatch, final virtual class
invocation and nongeneric null checks. All five authored/Raven positive entry points
return 42 in both engines, and both null entry points report NullReference in both.
Authoring, open-signature assertions and snapshot checks pass. This bounded test does not qualify variance,
constraints, inherited imported interface slots, imported conformance authoring or
all combinations of generic owners/methods. Full-library/default-format gates and
compiler Count/Dispose integration ownership remain unchanged.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in Raven's driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-interfaces fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/InterfaceProvider.dll -o fresh/RavenInterfaceConsumer.dll samples/metadata-forwarding/imported-interfaces/Consumer.rvn
cargo test --test cli_nominal_extended imported_interface_dispatch
cargo test -p neoclr-codegen --test linking imported_interface_dispatch
```

Copy fresh fixtures before engine tests. Rust validation uses CARGO_INCREMENTAL=0.
No public API or website feature change requires a snapshot/build refresh.
