# Imported abstract class dispatch

The provider declares an abstract Base.Read method. A separate consumer implements
it, constructs Derived, and invokes Read through a Base-typed variable. The direct
extended CLI output returns 42 in both engines against the full System.Runtime.

See [validation and reproduction](../../../docs/validation/cli-abstract-bases-20261127/README.md).
