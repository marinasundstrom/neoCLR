# Callable reference identity

`Consumer.rvn` compares a function binding with its copy and with a separate binding
of the same target through `Object.ReferenceEquals`. It returns 42 on .NET and in
both neoCLR output formats and execution engines.

Reference identity is distinct from the existing callable value-equality contract.
Direct function equality operators remain a neoCLR compiler-admission gap; the
native runtime contract and backend checks are tested separately.

See [the runner and evidence](../../../docs/validation/cli-callable-identity-20261127/README.md).
