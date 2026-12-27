# A value-type requirement on an interface receiver

Experiment branches in neoCLR and Raven: `experiment/self-struct`.

The library defines `ValueContract<E> where Self: struct` and an independent
`RequireStruct<T>` helper whose parameter has the ordinary `struct` constraint.
A consumer declares `Reading : ValueContract<int>`. Its generic forwarding
function takes just the interface bound:

```raven
func Forward<T, E>(value: T) -> T where T: ValueContract<E> => RequireStruct<T>(value)
```

The verifier builds the library, removes its Raven source, and starts separate
compiler processes for each consumer. The negative library must fail with
RAV0320 naming InvalidReading, Self, struct and ValueContract. The app passes a
Reading carrying 42 through Forward and checks the value on the interpreter and
the JIT. An unmodified SDK accepted the class and rejected forwarding T to the
struct-only helper.

Run with a matching development SDK and a Raven compiler containing the
experiment's neoCLR backend:

```sh
python3 docs/experiments/self-struct/verify.py --sdk /path/to/sdk --compiler /path/to/rvnc.dll
```

The prototype stores a compiler-owned marker on the interface in extended CLI
metadata. The receiving compiler checks conformance and emits the effective
value-type constraint on the generic forwarder. The existing engines execute that
method. The marker has no independent loader enforcement: an older compiler or a
different producer can emit a class claiming the interface. A platform contract
would require verifier/import policy for such artifacts.

The example uses a method type parameter E for the constructed interface bound.
The current native emitter rejected a forwarder with a single closed bound
`ValueContract<int>` (NEOMETA001). The experiment covers the neoCLR target and
the struct receiver requirement. Numeric receiver bounds and .NET projection
remain separate design questions.
