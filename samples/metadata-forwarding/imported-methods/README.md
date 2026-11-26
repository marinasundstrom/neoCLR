# Imported constructed member calls

Consumer.rvn exercises a static method and allocation followed by an instance method
on an imported generic class. Both public entries return 42. The provider is generated
by ExtendedImportedConstructedMethodChecks and retains ordinary CLI method signatures.

[Validation and commands](../../../docs/validation/cli-imported-methods-20261126/README.md).
This development sample does not qualify imported virtual/interface dispatch.
