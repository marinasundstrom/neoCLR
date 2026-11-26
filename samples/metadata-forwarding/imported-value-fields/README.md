# Imported struct field reads

Main and Generic each return 42 by reading a public field from a separately emitted
struct provider. The provider is authored by ExtendedImportedValueFieldChecks;
the Raven consumer covers both ordinary and constructed generic struct owners.

[Reproduction and both-engine evidence](../../../docs/validation/cli-imported-value-fields-20261126/README.md).
