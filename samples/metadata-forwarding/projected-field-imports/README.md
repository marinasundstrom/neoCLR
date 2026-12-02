# Return-type projection fields

`Holder<T>.Item` has type `ReturnType<T>` with T constrained as a function. Main
specializes it with `() -> int`, stores 42 and reads the field. The importing consumer
uses a separately compiled provider. This projection type is neoCLR-specific.

Use the [runner](../../../docs/validation/cli-projected-field-imports-20261202/run.py)
and [receipt](../../../docs/validation/cli-projected-field-imports-20261202/README.md).
