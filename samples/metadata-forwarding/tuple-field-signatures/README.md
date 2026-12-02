# Tuple fields across assemblies

`Consumer.rvn` stores a structural tuple, reads a copy and replaces the field.
`Importer.rvn` repeats the operation using a separately compiled provider. Both
return 42, demonstrating that the earlier tuple value is preserved.

Run the [validation runner](../../../docs/validation/cli-tuple-field-signatures-20261202/run.py)
for Native/ExtendedCli output in both engines and the local .NET control. See the
[receipt](../../../docs/validation/cli-tuple-field-signatures-20261202/README.md)
for prerequisites and supported boundaries.
