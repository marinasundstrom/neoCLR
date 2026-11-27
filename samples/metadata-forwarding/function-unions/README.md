# Function values in structural unions

`Consumer.rvn` widens a callback to `(() -> int) | int`, pattern-binds the function
alternative and invokes it. It returns 42 on .NET and in both neoCLR engines.
The explicit union annotation selects the conversion being demonstrated.

Extended CLI composes the existing union and function signatures in TypeSpecs.
Open function alternatives and function intersections are not qualified by this slice.
See [configuration, runner and evidence](../../../docs/validation/cli-function-unions-20261127/README.md).
