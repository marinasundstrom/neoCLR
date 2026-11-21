# Explicit unit storage

This minimal bootstrap fixture selects source-owned System.Void through the Runtime
Contract `unit` entry. Echo keeps Raven's ordinary no-result method ABI. Its consumed
nested call result initializes a unit local; the compiler materializes the selected default.
The extended image runs Example.Main in both neoCLR engines and returns 42.

Build with the compiler and metadata library from the corresponding unit-binding slice:

```sh
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/unit-binding/ownership.json -o fresh/RavenUnitBinding.dll samples/metadata-forwarding/unit-binding/Void.rvn samples/metadata-forwarding/unit-binding/Consumer.rvn
```

The assembly identity must match ownership.json. This is not a full core library;
see docs/validation/cli-unit-binding-20261121 for evidence and remaining gates.
