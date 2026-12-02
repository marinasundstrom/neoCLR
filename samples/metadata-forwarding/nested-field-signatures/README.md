# Nested nominal field imports

`Holder<T>.Item` stores a nested `Envelope.Payload<T>` struct. Both local and importing
consumers read its value and return 42. The explicit field tests imported storage.
See [validation](../../../docs/validation/cli-nested-field-signatures-20261202/README.md).
