# Method constraints

Main returns 42 through a struct-constrained identity function. Reference passes a
class instance through a class-constrained identity function. Constructor calls a
new()-constrained function with a concrete class having a public parameterless
constructor. All three return 42 in both engines.

[Compilation and validation](../../../docs/validation/cli-method-categories-20261121/README.md).
