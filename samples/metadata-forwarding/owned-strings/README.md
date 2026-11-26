# Source-owned String casts

The source-core fixture reuses the adjacent minimal foundations and primitives.
RootValue, Null and NoMatch each return 42; Mismatch terminates with InvalidCast.
Null intentionally uses a default-valued object local to test runtime null behavior.
Nullable signatures use locally declared marker constructors.

```sh
dotnet compiler/rvnc.dll neoclr --project samples/metadata-forwarding/owned-strings/OwnedStrings.rvnproj
```

This is a bounded core fixture, not the complete class library.
See [production marker qualification](../../../docs/validation/cli-nullable-library-20261126/README.md).

The fixture now also exercises nullable signatures and params calls with locally declared
production NullableAttribute/ParamArrayAttribute declarations. Markers.rvn supplies only
bounded Byte/FlagsAttribute foundations. RootValue verifies scalar flags and array aliasing.
