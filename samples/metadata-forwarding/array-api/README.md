# Full-core array API

The consumer checks initialized allocation and empty arrays, accumulates values
through a bound callback, and verifies the same result through the array iterator.
It returns 42 when all checks pass. The existing full System.Runtime implementation
runs in both engines without opcode rewriting.

See [validation and reproduction](../../../docs/validation/cli-array-api-20261127/README.md).
