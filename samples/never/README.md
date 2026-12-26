# Never in a Raven signature

Run this sample with a neoCLR development SDK that includes System.Never and a
matching Raven compiler. It prints `42`.

`Gate.Stop() -> !` terminates with `Panic`. The caller can write `return Stop()`
inside a method returning an integer because the call never produces a value.
Calling `Gate.Read(false)` ends the invocation with the message `Gate is closed`.

`Gate.ReadKnown() -> Result<int, !>` returns normally. Its successful result
carries an integer. Constructing its failure case would require a value of
`System.Never`.
