# Intersection namespace functions

`Echo<T>` carries a `First & Second` value across a generic namespace-function call.
The importing consumer calls the same function in a separately compiled provider.
Both return 42. Runtime intersection syntax is neoCLR-only.

Use the [runner](../../../docs/validation/cli-intersection-function-imports-20261202/run.py)
and [receipt](../../../docs/validation/cli-intersection-function-imports-20261202/README.md).
