# Inherited generic-interface dispatch

The provider's Base<T> implements Reader<T>. The consumer inherits that interface
through a generic class base and overrides Read in a concrete leaf. Calling through
Reader<int> returns 42 in both engines using direct extended CLI output and full core.

See [validation and reproduction](../../../docs/validation/cli-inherited-generic-interface-20261127/README.md).
