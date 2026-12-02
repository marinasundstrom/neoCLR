# Distinct imported explicit properties

Both implements Counter<int>.Count and Counter<bool>.Count separately. The consumer
calls through each interface view and returns 42. The provider is a separate assembly.

See the [runner and validation](../../../docs/validation/cli-imported-explicit-properties-20261202/README.md)
for Native, extended CLI and ordinary .NET execution.
