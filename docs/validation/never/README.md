# Never in control flow and match coverage

The Raven .NET tests compile and load a method returning an integer through
an exhaustive `Ok` match. They check the native .NET method signature of
a non-returning method, its attribute and the Raven.Core generic marker.
The running method returns 42 on its ordinary path and throws the expected
exception on its terminal path.

For neoCLR, build System.Runtime from source with the matching compiler, then
compile the [Never sample](../../../samples/never/Main.rvn) against that rebuilt
assembly. Both the interpreter and JIT printed `42` and exited successfully.
A second application used a getter returning `int` with a final call to an
application-defined `Stop() -> !`. Calling the getter on either engine produced
the same UserFault message and managed frames, including `System.Panic`,
`Gate.Stop` and the getter. Both processes exited with status 1.

A case with a directly required Never payload can be omitted. An ordinary
error payload, or an optional error payload that can be None, still needs a
matching arm. An unconditional call returning Never makes subsequent code
unreachable.

[Flow.rvn](Flow.rvn) exercises both outcomes of a conditional branch, logical
AND and logical OR. Its markers show which operands ran and whether execution
reached the next statement. Build `Flow.rvnproj` against the matching core,
then pass the engine's usual run command to the checker, once for each engine:

```sh
python3 check-flow.py neoclr run bin/neoclr/NeverFlow.dll --execution interpreter
python3 check-flow.py neoclr run bin/neoclr/NeverFlow.dll --execution jit
```

Include the SDK's usual module and JIT paths when running from a source build.
Each invocation checks six processes, including exit status and fault text.

For macOS ARM64 console AOT, build the same project with a development bundle
containing the matching compiler and core, then run its executable directly:

```sh
python3 scripts/build-native-project.py --project docs/validation/never/Flow.rvnproj \
  --bundle "$BUNDLE" --aot target/release/neoclr-codegen --output "$OUT"
python3 docs/validation/never/check-flow.py --native "$OUT/app"
```

All six cases produced identical stdout, stderr and exit status under the
interpreter, JIT and AOT using the same managed image. The three continuing
paths exited 0. The three terminal paths exited 1 with `UserFault: flow probe`
and matching managed frames through `System.Panic`, `Flow.Stop` and the caller.

## Where Never adds information

- `Dns.DecodeError` and `Socket.DecodeError` return an error value for each
  recognized native code. An unknown code calls `Panic`. Its return type lets
  that branch satisfy the decoder's signature without inventing a fallback error.
- `Never.Absurd<T>` takes an impossible argument and promises the caller a
  `T`. Its generic return type is what makes it useful in a typed expression.
- `FallibleIterator.Filter` forwards the source's associated error type. A
  genuinely infallible source can bind that type to `!`; a reader that can
  encounter an I/O or decoding error still needs its concrete error type.
- `Optional.None` is constructible. Its propagation residual is unit, which
  carries no data but can occur. Giving it the type `!` would claim that
  propagation on `None` is impossible.
- On .NET, Raven.Core's `Optional.UnwrapOrThrow` and `Result.UnwrapOrThrow`
  both return the payload on success. Only the throwing branch is terminal.
  Their existing payload return types express that distinction.
