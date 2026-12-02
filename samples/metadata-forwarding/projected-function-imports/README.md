# Projected namespace-function imports

Echo<T> forwards ReturnType<T> with T constrained as a function. Main specializes
it with () -> int and returns 42; the importer calls a separately compiled provider.
This exercises existing reader-backed constrained-function imports.

Use the [runner](../../../docs/validation/cli-projected-function-imports-20261202/run.py)
and [receipt](../../../docs/validation/cli-projected-function-imports-20261202/README.md).
