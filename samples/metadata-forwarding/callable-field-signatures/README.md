# Callable fields across assemblies

`Consumer.rvn` stores a function in a field, loads it and invokes it to return 42.
`Importer.rvn` repeats the operation using a separately compiled provider.

The [validation runner](../../../docs/validation/cli-callable-field-signatures-20261202/run.py)
compiles Native/ExtendedCli output and runs both engines, plus a local .NET control.
See the [receipt](../../../docs/validation/cli-callable-field-signatures-20261202/README.md).
