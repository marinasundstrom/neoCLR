# Source-owned String casts

The source-core fixture reuses the adjacent minimal foundations and primitives.
RootValue, Null and NoMatch each return 42; Mismatch terminates with InvalidCast.
Null intentionally uses a default-valued object local to test runtime null behavior.
Nullable-annotated source-core signatures are a separate open persistence gap.

```sh
dotnet compiler/rvnc.dll neoclr --project samples/metadata-forwarding/owned-strings/OwnedStrings.rvnproj
```

This is a bounded core fixture, not the complete class library.
See [qualification](../../../docs/validation/cli-owned-strings-20261126/README.md).
