# Union fields across assemblies

`Consumer.rvn` saves a union field value, replaces the field with a different case,
and returns 42 by matching the earlier value. `Importer.rvn` uses the same class
from a separately compiled provider.

Run the [validation runner](../../../docs/validation/cli-union-field-signatures-20261202/run.py)
for both formats/engines and the .NET control. See the
[receipt](../../../docs/validation/cli-union-field-signatures-20261202/README.md).
