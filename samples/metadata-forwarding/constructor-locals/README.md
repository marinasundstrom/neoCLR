# Constructor local initialization

Holder's nullable-field initializer produces local initialization before its base
constructor call. The fixture checks that prefix explicitly. Main constructs Holder
and returns 42 in both execution engines.

[Build instructions, validation and limits](../../../docs/validation/cli-constructor-locals-20261126/README.md).
