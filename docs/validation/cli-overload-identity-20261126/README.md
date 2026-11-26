# Extended method identity — 2026-11-26

Full System.Runtime emission succeeds, but Rust decoding rejected
TypeReflectionExtensions.CreateInstance and CreateInstance<T> with identical TypeInfo,
Object[] parameters. The extended reader omitted generic arity from its duplicate key.
It now uses owner, namespace, name, parameters, instance shape and generic arity,
matching the existing VM identity. Return types remain outside that key. No metadata
encoding, Raven source semantics, compiler implementation, or Runtime Contract change.

Authored and Raven Pick()/Pick<T>() calls return 42 together in both execution engines.
The authored image also passes CLR execution and exact C# snapshot readback. An extra
nongeneric Other() MethodDef is renamed to Pick using its string heap index: the Rust
reader still rejects the resulting true duplicate. Existing malformed generic scope,
owner, arity and target fixtures remain covered, as do structural generic forwarding.

Commands (repository SDK environments):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-methods /tmp/generic-arity-final-20261126
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o /tmp/RavenGenericArity.dll samples/metadata-forwarding/generic-methods/Consumer.rvn
cargo test --test cli_nominal_extended generic_method
cargo test -p neoclr-codegen --test linking cli_generic_method
cargo run --bin neoclr -- disassemble target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll /tmp/full-core-arity-20261126.neoil
```

Final fixtures are copied to tests/fixtures/cli-generic-methods. Four interpreter/decoder
tests and two native tests pass. Full-core decode advances to "Self requires an
interface method owner"; it does not yet load or execute. This is a reader correction,
not full-library qualification. Dependent libraries and default-format migration remain
open. Existing CLI generic method research and VM identity contract apply; no new
platform semantics or public API. Website content reviewed: no capability/API change
requiring reference regeneration or website build. Raven compiler discrepancies remain
for the eventual bootstrapping integration handoff.
