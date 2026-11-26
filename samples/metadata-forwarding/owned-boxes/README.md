# Boxing with a source-owned Object root

This source-core fixture reuses the minimal Object, ValueType and primitive declarations
from the adjacent fixtures. Roundtrip<T> boxes and unboxes a value; RootValue returns
42. The output owns its core identity and must not acquire a self AssemblyRef.
It is a bounded persistence fixture, not a usable core library.

```sh
dotnet compiler/rvnc.dll neoclr --project samples/metadata-forwarding/owned-boxes/OwnedBoxes.rvnproj
```

The host explicitly selects this image's Object root in both execution engines.
See [qualification](../../../docs/validation/cli-owned-boxes-20261126/README.md).
