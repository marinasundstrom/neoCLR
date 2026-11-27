# Imported class inheritance

Compile Provider.rvn as a library, then Consumer.rvn as a separate executable. The
consumer chains the imported base constructor, adds its own private storage and
overrides Read. Calling through a Base-typed variable returns 42 in both engines.
Both assemblies use extended CLI and the full System.Runtime library.

See [validation and reproduction](../../../docs/validation/cli-external-bases-20261127/README.md).
