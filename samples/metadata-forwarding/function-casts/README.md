# Object-held function values

`Consumer.rvn` stores a function value in Object, pattern-binds it back to `() -> int`,
and invokes it. The result is 42. Explicit annotations select the function shape and
Object view under test; pattern binding supplies the recovered callback type.

The same source is checked on .NET and in both neoCLR execution engines. neoCLR's
extended output uses `isinst` with the structural function TypeSpec; it does not
synthesize a nominal delegate type. Existing function matching semantics are unchanged.

See [configuration, runner and evidence](../../../docs/validation/cli-function-casts-20261127/README.md).
