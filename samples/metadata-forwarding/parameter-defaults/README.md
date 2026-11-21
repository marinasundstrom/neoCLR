# Optional arguments across an assembly boundary

Library.rvn declares scalar defaults and a nominal Token default. Consumer.rvn is
compiled separately against its extended CLI artifact, then executed in both engines.
Main, Explicit and Nominal each return 42. Runtime calls still require every argument;
the compiler supplies values for source calls that omit optional arguments.

See [commands and validation](../../../docs/validation/cli-parameter-defaults-20261121/README.md).
