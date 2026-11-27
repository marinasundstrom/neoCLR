# Open nominal union persistence

`Consumer.rvn` round-trips `Payload<T> | int` through method and declaring-type generic
scopes, narrows the result and returns 42. `Importer.rvn` is a retained failing generic
import probe, not a supported execution example.

See [validation and commands](../../../docs/validation/cli-open-nominal-unions-20261127/README.md).
