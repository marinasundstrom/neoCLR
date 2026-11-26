# Array backing in extended CLI

This source-core fixture selects System.Array<T> using the existing iteration Runtime
Contract. RootValue sends an initialized array through its static Echo member and
reads 42. The private T[] field describes the nominal backing; this is a minimal
persistence fixture, not a replacement for the production Array<T> implementation.
Empty iteration interfaces supply contract ownership only; iteration is not exercised.

Compile ArrayMembers.rvnproj using the matching Raven driver/metadata library.
The interpreter and native tests use the emitted source-core image as their Object
root. The accompanying authored fixture exercises Array<T>.Create with newarr and
a generic array local, plus CLR execution and invalid metadata controls.

See [qualification](../../../docs/validation/cli-array-backing-20261126/README.md).
