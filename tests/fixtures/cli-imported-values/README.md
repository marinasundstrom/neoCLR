# Imported nominal signature fixtures

Generated with .NET System.Reflection.Metadata, using ordinary ECMA-335 tables,
TypeRef/AssemblyRef scope and VALUETYPE/CLASS signatures. No #Nex category hint.
The provider is the existing `../cli-nominal-extended/ValueBoxes.dll` fixture.

```sh
dotnet run --project tests/fixtures/cli-imported-values/generator -- tests/fixtures/cli-imported-values
```

`ValueForward.dll` forwards `Example.Payload` by value. `WrongClassForward.dll`
uses the same provider reference but falsely describes Payload as CLASS. The internal
loader test supplies an explicit declaration catalog, then links the valid lowered
consumer with its provider and synthetic core and verifies interpreter round-tripping.
Standalone public decode still rejects the unresolved import. These are loader tests,
not evidence of Raven emission or native-engine qualification of imported values.


`AuthoredValueForward.dll` is emitted by the metadata facade's
`--extended-imported-signatures` checks, using the existing ValueBoxes provider.
`RavenValueForward.dll` is compiled from `samples/metadata-forwarding/imported-values/Consumer.rvn`
and references RavenValueBoxes. Both pass interpreter/native tests. The authoring check
also executes its standard imported struct signature on .NET and verifies inconsistent
CLASS/VALUETYPE rejection plus exact provider category checks. MVIDs from the facade
builder are intentionally generated per authoring run; fixture hashes identify the
specific validated artifacts.


`ImportedBoxes.dll` is produced by `--extended-imported-boxes`; it uses TypeRef
box/isinst/unbox.any and ldobj/stobj operands. `RavenImportedBoxes.dll` comes from
`Boxes.rvn` with the same Raven provider. Both have interpreter/native round-trip and
guest null/mismatch checks. The C# authoring check also executes on .NET.
