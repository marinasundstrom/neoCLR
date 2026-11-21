# Value-operation persistence fixture

These minimal source-owned Value/helper declarations exercise the compiler's existing
bootstrap contract. Applications should use the real System.Runtime.Value API instead
of redefining it. The ownership manifest makes the test-only selection explicit.

Main and Match return 42; Mismatch terminates with RuntimeError. TupleForward transports
a supplied tuple through Value. NullMain preserves a typed-null string payload.
The metadata/native tests supply the tuple using an existing native-format caller.
See [commands and limits](../../../docs/validation/cli-value-operations-20261121/README.md).
