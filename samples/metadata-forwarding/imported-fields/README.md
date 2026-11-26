# Imported field access

Consumer.rvn allocates an imported generic reference class, stores and reads its
public Item field, then stores and reads a nongeneric static field. The result is 42.
The provider is authored by ExtendedImportedFieldChecks in the metadata test project;
it deliberately includes private padding before Item to exercise resolved layout.

[Build instructions and both-engine evidence](../../../docs/validation/cli-imported-fields-20261126/README.md).
