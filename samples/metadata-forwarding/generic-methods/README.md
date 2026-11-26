# Generic method forwarding

Compile Consumer.rvn with Raven's neoCLR target and `--extended-cli --library` using
the matching metadata assembly and CoreProbe reference. Main and DoubleMain return 42.
TupleForward preserves a structural tuple through generic method calls; the runtime
contract tests supply the tuple using an existing native-format consumer.

See [qualification](../../../docs/validation/cli-generic-methods-20261121/README.md)
for commands and remaining limitations.

OverloadMain calls Pick() and Pick<int>() with the same argument list and returns 42.
The extended reader distinguishes generic arity, as the VM already does; return type
alone does not distinguish overloads.
