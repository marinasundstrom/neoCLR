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
