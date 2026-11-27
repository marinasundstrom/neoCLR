# Open nominal union persistence

`Consumer.rvn` round-trips `Payload<T> | int` through method and declaring-type generic
scopes, narrows the result and returns 42. `Importer.rvn` exercises a generic call across assemblies.

See [validation and commands](../../../docs/validation/cli-authored-union-imports-20261127/README.md).
