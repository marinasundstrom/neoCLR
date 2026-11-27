# Generic function alternatives in unions

`Consumer.rvn` forwards `((T) -> T) | int` through a generic function and a static
method on a generic class, then pattern-binds and invokes the Int32 callback.
Main returns 42. This exercises method (MVAR) and declaring-type (VAR) scope.

The authored companion also stores the open union in a local and uses it as a
castclass TypeSpec operand before specializing and invoking the callback.
See [validation](../../../docs/validation/cli-open-function-unions-20261127/README.md).
