# Dynamic array allocation usage

Consumer.rvn shows the new `ArrayReflection.Create(TypeInfo, int)` overload and
existing reflection access methods. Pass an **array** TypeInfo, for example
`typeof(int[])`; slots start at zero/null. Invalid descriptors and negative lengths
fail terminally.

This is a usage example, not a qualified standalone extended-CLI fixture. The
[validation record](../../../docs/validation/dynamic-array-allocation-20261121/README.md)
distinguishes the passing interpreter/native service tests from open Raven
bootstrap/metadata prerequisites. No experimental core stubs are application APIs.
