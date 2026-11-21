# Constructed value isinst — 2026-11-21

The full-core writer stopped at Ptr<T>.Equals(object), whose Raven pattern tests a
boxed constructed value type. This slice enables local constructed value operands
in standard isinst TypeSpecs and routes loader validation through existing boxed-value
TypeSpec validation. Runtime representations and semantics do not change.

Validation:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-constructed-isinst fresh/authored
dotnet matching/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenConstructedIsinst.dll samples/metadata-forwarding/constructed-isinst/Consumer.rvn
cargo test --test cli_nominal_extended constructed_value_isinst
cargo test -p neoclr-codegen --test linking cli_constructed_value_isinst
cargo test --test cli_nominal_extended local_value_boxes
python3 scripts/build-api-docs.py --check
```

The authored fixture checks byte-identical C# snapshots and actual isinst TypeSpec
operands. Both ordinary and extended images execute on .NET: matching retains the
same box reference, another generic argument and null produce null. Main/Null/Mismatch
return 42; Main compares references after isinst instead of merely unboxing the payload.

Raven's four entry points verify extraction of Payload<int>'s value, mismatch against
Payload<bool>, null input, and successful testing through Payload<T>.Matches inside
an open generic owner. Together with the authored entry points these cover seven
executions per engine. The runtime test also checks that IsInstance retains a
constructed type operand, rather than erasing it to an unconstructed definition.
The focused existing nongeneric boxing/copy-semantics regression remains covered.

Initial execution exposed the loader's TypeDef/TypeRef-only storage guard. Reusing
boxed-value TypeSpec validation fixes that persistence gate while retaining nominal
value/storage and generic-scope checks. No new opcode, #Nex feature or public API
signature is needed. Castclass value targets and imported generic value targets are
not newly admitted. Raven compiler source and Runtime Contract configuration are
unchanged; the compiler used the rebuilt adjacent metadata library.

Full-core retry (`rvnc neoclr --project target/cli-constructed-isinst-20261121/full-core/full-core.rvnproj`)
passes Ptr<T>'s reference test and reaches unsupported `ReturnType<!!0>` signature
persistence. The diagnostic now prints that signature instead of “unclassified”.
Complete core emission/execution and default-format qualification remain open.
