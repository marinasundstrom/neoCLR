# Pointer equality and full-core decoding — 2026-11-26

The full source-core image failed in Ptr<T>.Equals at ceq with two Ptr<VAR 0>
operands. Extended body decoding now admits matching pointer operands for ceq,
beq and bne.un. These lower to the existing pointer equality operation. Interpreter
pointer equality compares target and address, without dereferencing, checking liveness
or comparing allocation tracking. The existing verifier still requires matching types.

Native value admission now accepts equality for matching raw pointer targets. Native
emission uses address-lane icmp equality. Its value profile also admits existing
ptr.fromint for supported pointer targets: it requires a native-width integer and
preserves the address lane. This enables the native test host to supply nonzero
addresses without allocation or dereferencing. It introduces no new guest API or
extended CLI opcode.

Authored and Raven Equal, BranchEqual and BranchNotEqual receive (0,0), (1,1), (1,2),
(0,1), (1,0) through an explicit native-format host. The authored fixture additionally
executes generic Cell<T>.Same through a constructed owner. CLR DynamicMethod controls
execute all fifteen authored comparison cases. Ordinary pointer storage and malformed
signature checks remain covered. A mutated Int32*/SByte* comparison remains rejected.

This is a bounded port of existing typed-pointer equality, not complete CLI native-int
interchangeability. Ordered pointer comparisons, mixed pointer targets and general
native-int/pointer stack interoperability remain migration gaps; rejection does not
establish a new permanent language rule. Primary comparison references:
[CLI Partition III](https://download.microsoft.com/download/7/3/3/733ad403-90b2-4064-a81e-01035a7fe13c/ms%20partition%20iii.pdf)
and [ceq](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ceq).

Commands with repository SDK environment:
```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-pointers /tmp/pointer-equality-reviewed-20261126
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project docs/validation/cli-pointers-20261121/sample.rvnproj
cargo test --test cli_nominal_extended pointer_
cargo test -p neoclr-codegen --test linking pointer_
cargo run --bin neoclr -- disassemble target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll /tmp/full-core-pointer-equality-20261126.neoil
```

Copy matching Pointers/RavenPointers and MixedPointerTargets images into cli-pointers
fixtures. Existing ownership/unsafe Runtime Contract configuration is unchanged.
Compiler source is unchanged. Full-core disassembly succeeds (309713 lines); this proves
decoding, not load-set validation, verification, initialization, execution or dependent
library compilation. Those and the default-format switch remain open.

Results: four interpreter/decoder tests, three native tests and fifteen CLR pointer comparisons pass.
