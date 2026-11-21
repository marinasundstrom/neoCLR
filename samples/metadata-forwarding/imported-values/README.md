# Imported nominal value signatures

`Consumer.rvn` forwards the public `Example.Payload` struct from the existing
[value-boxing provider](../value-boxing/Box.rvn). The extended writer emits a standard
AssemblyRef-scoped TypeRef with VALUETYPE parameter/result signatures. No carrier or
consumer-side type-category extension is introduced.

Validated with Raven unified main's compiler and the matching metadata library:

```sh
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-nominal-extended/RavenValueBoxes.dll -o fresh/RavenValueForward.dll samples/metadata-forwarding/imported-values/Consumer.rvn
```

Supply both consumer and provider PE images to the explicit dependency-set loader,
with the matching core selection. Runtime tests construct Payload(42), forward it and
call its public Number getter in interpreter and native ARM64. The getter is used
because Raven's property backing field is private. This is not a full class-library
build. Native Character binding and generic/nested nominal imports remain unsupported. See the [validation record](../../../docs/validation/cli-imported-emission-20261121/README.md).


`Boxes.rvn` extends the same provider scenario with boxing, a type test and unboxing.
Compile it using the command above with the new source/output names. The positive
branch must match Payload; its fallback would attempt an invalid string unbox and fail.
Guest harnesses additionally test `Matches` with null and an unrelated String. Both
engines preserve existing boxed-value/reference semantics. The authored fixture also
qualifies imported ldobj/stobj through initialized managed storage.


`Character.rvn` forwards canonical `System.Character` from RavenGraphemeStorage.
Run Raven's `NeoClrMetadataProbe --grapheme-driver <matching-driver> <neoclr-root>
<fresh-output>` to compile both provider and consumer using the explicit bootstrap
ownership manifest. Standard TypeRef/VALUETYPE signatures retain that provider;
UTF-8 grapheme storage is resolved from its #Nex binding. Both engines preserve the
multi-codepoint character. The authored counterpart also covers managed copy and
boxing. A richer bootstrap-source boxing example still needs Object dependency
mapping; no full-core qualification is claimed.
[Evidence](../../../docs/validation/cli-imported-grapheme-20261121/README.md).


`CharacterBoxes.rvn` extends Character forwarding to boxing, a type test and unboxing.
Its fallback deliberately attempts a wrong-type unbox, so success requires the type test.
Generate BoxingCore.dll with the metadata test executable's `--extended-boxing-core`
option. This bounded host-authored fixture co-owns Object, ValueType and Character;
`boxing-ownership.json` identifies its authoring source for consumer configuration.
Raven's `--grapheme-boxing-driver <driver> <neoclr-root> <fresh-output>` regression
uses that fixture with `--object-library BoxingCore`, checks missing-owner rejection,
and emits the source consumer. Both engines execute it with the same explicit root.
It is not a full-core bootstrap. See the
[validation record](../../../docs/validation/cli-selected-object-boxing-20261121/README.md).
