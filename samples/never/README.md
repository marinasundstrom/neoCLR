# Never in a Raven signature

Run this sample with a neoCLR development SDK that includes System.Never and a
matching Raven compiler. It prints `42`.

`Gate.Stop() -> !` terminates with `Panic`. The caller can write `return Stop()`
inside a method returning an integer because the call never produces a value.
Calling `Gate.Read(false)` ends the invocation with the message `Gate is closed`.

`Gate.ReadKnown() -> Result<int, !>` returns normally. Its successful result
carries an integer. Constructing its failure case would require a value of
`System.Never`.

Raven marks statements after a call to `Gate.Stop()` as unreachable. The
Preview 21 core still declares `System.Panic(message)` with a unit return,
and the compiler recognizes it as a terminal runtime call.

Match exhaustiveness currently checks the declared cases of `Result<int, !>`.
A `match` expression must include `Failure` even though its payload type
has no values.
