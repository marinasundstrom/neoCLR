# Terminal failure from an enum match

Main returns 42. Failure supplies an undeclared enum value to an exhaustive match over
its declared cases, reaching Raven's existing terminal guard. neoCLR reports UserFault
with "Non-exhaustive match"; no catchable exception is introduced.

Compile as an extended-CLI library using the matching Raven/metadata bundle and CoreProbe.
See [validation](../../../docs/validation/cli-terminal-failure-20261121/README.md).
