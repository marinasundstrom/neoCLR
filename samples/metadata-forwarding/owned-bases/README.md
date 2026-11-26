# Implicit owned core bases

This source-core fixture reuses minimal foundations and primitives from the adjacent
samples. It declares an ordinary reference class, a struct with storage, and an enum.
RootValue reads a constructed struct and converts through the enum, returning 42.
It is a bounded persistence fixture, not a complete System.Runtime implementation.

```sh
dotnet compiler/rvnc.dll neoclr --project samples/metadata-forwarding/owned-bases/OwnedBases.rvnproj
```

See [qualification](../../../docs/validation/cli-owned-bases-20261126/README.md).

The consumer also constructs Reference, exercising the owned Object constructor call.
