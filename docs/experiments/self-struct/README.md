# A value-type requirement on an interface receiver

Qualification fixture for the development Raven compiler and neoCLR runtime.

The library defines `ValueContract<E> where Self: struct` and an independent
`RequireStruct<T>` helper whose parameter has the ordinary `struct` constraint.
The app can forward a value using the open interface bound:

```raven
func Forward<T, E>(value: T) -> T where T: ValueContract<E> => RequireStruct<T>(value)
```

A second library imports only the compiled contract and fixes the interface argument to `int`:

```raven
public func ForwardInt<T>(value: T) -> T where T: ValueContract<int> => RequireStruct<T>(value)
```

That second library also derives a named interface from the imported contract:

```raven
public interface ReadingContract : ValueContract<int> {
}
```

The app declares `Reading : ReadingContract`. Its third forwarder relies on
the inherited receiver requirement:

```raven
func ForwardReading<T>(value: T) -> T where T: ReadingContract => RequireStruct<T>(value)
```

The verifier removes each library's source after building it. Both engines
must print 42 through the open bound, 73 through the closed bound and 91
through the derived interface. Classes declaring either interface must fail
with RAV0320 at conformance. A struct implementing `ValueContract<string>`
must also fail when passed to the imported `ForwardInt`.

Run with a matching development SDK and a Raven compiler containing the
experiment's neoCLR backend:

```sh
python3 docs/experiments/self-struct/verify.py --sdk /path/to/sdk --compiler /path/to/rvnc.dll
```

The compiler records the receiver requirement on the interface in native image
metadata and emits the effective value-type constraint on the forwarder. The
loader checks transitive interface conformance before execution, including
classes emitted by older compilers. To exercise that boundary, add
`--legacy-compiler /path/to/older/rvnc.dll` to the verifier command. The older
compiler must support the surrounding project and native metadata format.

The compiler that defines the interface must understand the receiver clause. An old compiler that drops it emits a different contract. Use a matching development toolchain to build contract libraries.

The native method-bound encoding supports an imported unary interface whose
argument is a method parameter or a supported primitive. This fixture exercises
`int`. Numeric receiver constraints and .NET projection remain open.
