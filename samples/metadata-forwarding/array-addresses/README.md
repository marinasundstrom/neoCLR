# Array element addresses

`Consumer.rvn` is a compiler-gap reproduction: Raven currently rejects `ref values[0]`
before emitting metadata. It is intentionally not a qualified executable sample.

`Provider.rvn` is the passing Raven side of the runtime-boundary test. The metadata
test command `--array-address-raven` authors a caller that passes an array-element
address to its `Write(ref int)` function. Both engines return 42.

See [validation and reproduction](../../../docs/validation/cli-array-addresses-20261127/README.md).
