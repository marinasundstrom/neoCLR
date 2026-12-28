# Never in a Raven signature

`Gate.Stop() -> !` calls `System.Panic`, which terminates the invocation.
A caller can write `return Stop()` in a method returning an integer. Raven
also marks statements after an unconditional call to `Stop()` as unreachable.

`Gate.ReadKnown() -> Result<int, !>` returns normally. Its `Ok` case carries
an integer. A `Failure` would need a value of `!`, so the sample matches only
`Ok` and prints `42`. In contrast, `Result<int, Optional<!>>` can carry
`Failure(None)`.

Use the development compiler and matching core for this sample. Preview 21
recognizes `-> !` calls but still requires both match arms and declares
`Panic` with a unit return.
