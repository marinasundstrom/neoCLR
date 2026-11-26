# Source-owned String casts

The source-core fixture reuses the adjacent minimal foundations and primitives.
RootValue, Null and NoMatch each return 42; Mismatch terminates with InvalidCast.
Null intentionally uses a default-valued object local to test runtime null behavior.
Nullable signatures use locally declared marker constructors.

```sh
dotnet compiler/rvnc.dll neoclr --project samples/metadata-forwarding/owned-strings/OwnedStrings.rvnproj
```

This is a bounded core fixture, not the complete class library.
See [marker qualification](../../../docs/validation/cli-owned-markers-20261126/README.md).

The fixture now also exercises nullable signatures and params calls with locally declared
metadata markers. Markers.rvn contains bounded test declarations, not the full attribute API.
