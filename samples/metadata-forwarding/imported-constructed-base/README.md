# Imported constructed class base

The provider owns Base<T> and its private storage. The consumer forwards U through
Derived<U>, adds local storage, and overrides Read in Leaf. Calling through a provider
Base<int> reference returns 42 in both engines using extended CLI and full core.

See [validation and reproduction](../../../docs/validation/cli-imported-constructed-base-20261127/README.md).
