# Jagged-array field imports

The local and importing consumers read `Holder<int>.Values`, index `[[40, 2]]` and
return 42. The public field deliberately exercises imported field signatures.
See [validation](../../../docs/validation/cli-jagged-field-imports-20261127/README.md).
