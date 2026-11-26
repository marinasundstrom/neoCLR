# Imported constructors

Consumer.rvn allocates Counter(42) from the separately authored provider and reads
its field. It returns 42 in both execution engines. Generate the provider with
ExtendedImportedConstructorChecks; see [reproduction and evidence](../../../docs/validation/cli-imported-constructors-20261126/README.md).

FullCore.rvnproj is a separate production-core probe allocating and cancelling a
CancellationTokenSource. It now compiles and returns 42 in the interpreter; native
execution currently stops at constructor-prefix validation. It is retained for the
next native slice, not claimed as a passing native sample.
