# A value-type requirement on an interface receiver

Experiment branches in neoCLR and Raven: `experiment/self-struct`.

The library defines `ValueContract<E> where Self: struct` and an independent
`RequireStruct<T>` helper whose parameter has the ordinary `struct` constraint.
A consumer declares `Reading : ValueContract<int>`. Its generic forwarding
function takes just the interface bound:

```raven
func Forward<T, E>(value: T) -> T where T: ValueContract<E> => RequireStruct<T>(value)
```

A second library imports only the compiled contract and fixes the interface argument to `int`:

```raven
public func ForwardInt<T>(value: T) -> T where T: ValueContract<int> => RequireStruct<T>(value)
```

The verifier removes each library's source after building it. The app forwards
`Reading(42)` through the open bound and `Reading(73)` through the imported
closed bound. Both the interpreter and JIT must print 42 and 73. A class declaring
the interface must fail with RAV0320 at conformance. A struct implementing
`ValueContract<string>` must also fail when passed to the imported `ForwardInt`.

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

The native method-bound encoding supports an imported unary interface whose
argument is a method parameter or a supported primitive. This fixture exercises
`int`. Numeric receiver constraints and .NET projection remain open.
