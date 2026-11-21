# Imported nullable reference annotations

Library.rvn declares nullable string parameters/results and nullable array elements.
Compile it as RavenNullable.dll, then compile Consumer.rvn using that artifact as a
reference. The consumer passes null and returns 42 after the identity call.

This preserves .NET-style explicit annotations without changing physical signatures
or adding runtime null checks. See [commands and validation](../../../docs/validation/cli-nullable-20261121/README.md).
