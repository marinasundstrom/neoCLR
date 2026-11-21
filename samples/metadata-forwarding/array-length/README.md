# Array length

Main, Bytes, References, Jagged and Empty return 42. Null reads the length of an
uninitialized reference element in an ordinary initialized jagged array and ends
with the existing NullReference fault. Both engines are covered.

See [validation](../../../docs/validation/cli-array-length-20261121/README.md) for
compilation commands, bootstrap requirements and remaining full-core work.
