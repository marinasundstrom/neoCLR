# Extended logical-module fixtures

`module-library.dll` and the mutation-offset report are produced by:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-modules tests/fixtures/cli-modules
```

`TupleConsumer.dll` is actual Raven direct-driver output from
[ForwardModule.rvn](../../../samples/metadata-forwarding/ForwardModule.rvn), using
`--extended-cli --library`, the matching native core, and
`tests/fixtures/cli-authoritative/tuple-library.dll`. The source declares
`Example.App.Forward` and empty `Example.Empty`. Output and dependency identity
remain `TupleConsumer`/`TupleLibrary` for the existing tuple host.

[Validation and hashes](../../../docs/validation/extended-cli-modules-20261114/README.md).
The new required #Nex bit is 0x10; old readers reject it. Existing fixture families
without a manifest remain unchanged.
