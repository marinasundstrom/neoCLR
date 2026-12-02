# Generic union fields

`Holder<T>.Item` stores `Payload<T> | int`. The consumer saves a payload, replaces
the field with an integer and extracts 42 from the saved payload. The importer
performs the same operations through a separately compiled provider.

The [runner](../../../docs/validation/cli-generic-union-fields-20261202/run.py)
checks Native/ExtendedCli output in both engines and the .NET control. See the
[receipt](../../../docs/validation/cli-generic-union-fields-20261202/README.md).
