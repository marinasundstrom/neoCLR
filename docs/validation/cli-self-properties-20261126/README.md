# Interface Self properties — 2026-11-26

The full source-core image fails in Rust Property signature parsing: the general
signature reader rejects Self before the existing property-specific interface-owner
check. C# writer/readback already permit this signature. Rust now reads the shape,
then checks declaring-type parameter scope, absence of method parameters and interface
ownership. Accessor/signature equality is unchanged. No new signature tag or semantics.

This ports the existing [Self contract](../../self-types.md): Self can describe
interface properties, not concrete-owner properties or storage. Extended Property rows
and accessor MethodDefs retain the same encoding. Owner-relative substitution remains
the runtime contract; Self is not an ordinary nominal type or CLR feature.

The authored fixture adds Current: Self and Item(Self): Self on Related, with concrete
Box implementations. Raven adds Current: Self and consumes the concrete implementation.
The Rust test inspects Self preservation and accessor association before executing Main.
The authored indexed signature is checked separately. A corrupted concrete Box property
uses the Self signature and is rejected by both readers; prior invalid interface/member
owner fixtures remain covered. Exact C# snapshot readback passes. No ordinary CLR
execution is claimed for the neoCLR Self extension.

Commands with repository SDK environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-self-interfaces /tmp/self-properties-20261126
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-ownership samples/metadata-forwarding/self-interfaces/Consumer.ownership.json -o /tmp/RavenSelfInterfaces.dll samples/metadata-forwarding/self-interfaces/Consumer.rvn
cargo test --test cli_nominal_extended self_
cargo test -p neoclr-codegen --test linking cli_self_interface_edges
cargo run --bin neoclr -- disassemble target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll /tmp/full-core-properties-20261126.neoil
```

Copy the two positive images and InvalidPropertyOwner.dll into cli-self-interfaces
fixtures before Rust checks. The Raven ownership file requires the exact assembly
name RavenSelfInterfaces and supplies its existing Self Runtime Contract mapping.
No compiler source, target semantics or Runtime Contract configuration change.

Full-core decoding advances to "constructed method definition/signature mismatch".
Full runtime loading/execution, dependent libraries and default-format migration remain
open. Website/API content reviewed: this corrects an existing reader contract, with
no public API change or snapshot regeneration; no website build required.

Results: four focused interpreter/decoder tests and one native test (both images) pass.
