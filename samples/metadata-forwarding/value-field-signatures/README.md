# Nominal value field imports

`Holder<T>.Item` stores a `Payload<T>` struct. Both local and importing consumers
read `Holder<int>.Item.Value` and return 42. The explicit field tests imported storage.
See [validation](../../../docs/validation/cli-value-field-signatures-20261202/README.md).
