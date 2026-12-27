# Generics

> **Preview availability** — Generic parsing and function-dependent signatures require the development toolchain.

A generic configuration reader can use the fallback value to infer both the type to parse and the error the caller can handle. The same reader can read a price as a Decimal, an attempt count as a byte, and an opening day as a Date.

<a id="generic-parsing-development"></a>

## Generic parsing

```raven
func ReadSetting<T>(settings: Map<string, string>, key: string, fallback: T, culture: Culture) -> Result<T, T::ParseError> where T: System.Parsable {
    if settings.Find(key) is Some(let text) {
        return T.Parse(text, culture)
    }
    return Ok(fallback)
}
```

The reader calls `T.Parse` only when the key exists. If the key is absent, it returns `Ok(fallback)`. A malformed or out-of-range setting takes the error path even when a fallback was supplied.

| Call in the sample | What the caller observes |
| --- | --- |
| Read `price` with `0m` and `Culture.SwedishSweden` | `"12,50"` parses as Decimal. Printing it with invariant culture and `F2` gives `12.50`. |
| Read `attempts` with `(byte)3` and `Culture.Invariant` | `"300"` exceeds the byte range. The caller matches `Failure(NumberParseError.Overflow)` and prints `Attempts must fit in a byte.` |
| Read `openingDay` with a Date fallback and `Culture.ArabicEgypt` | `"٢٠٢٤-٠٢-٢٩"` parses as leap day. The invariant display is `2024-02-29`, and the error type is `DateTimeParseError`. |

The fallback determines `T`. Its implementation of `Parsable` supplies `T::ParseError`, so the caller can match the concrete error. [Read the configuration parsing sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/parsable/Main.rvn).

## Generic types keep their element types

Collections are a familiar example. `ArrayList<string>` exposes string elements;
`ArrayList<int>` exposes integer elements. Their shared definition does not require
callers to store everything as Object and cast it back.

```raven
let source = ArrayList<long>()
source.Add(42L)
let copy = source.Copy()
copy[0] = 7L
```

This excerpt comes from the [generic collection sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/raven-target/samples/library-generic-collections.rvn).
Copy creates another sequence; it follows each element's normal value/reference
semantics. Generics do not imply deep copying. See [Collections](../collections/).

User-defined classes, structs, records and unions can also carry type parameters.
Fields and members retain those parameters in the definition, then substitute the
chosen arguments. A reference-type container still has object identity; a value-type
container still copies its fields. That choice is independent of being generic.
`Optional<T>` and `Result<T, E>` use ordinary library-defined generic unions to
retain payload types across their cases; see [Outcomes](../outcomes/).

## Generic methods and inference

A generic function or method has its own type parameters, separate from those of
its containing type. A function can accept and return the same `T`, or transform
one type into another. Raven can infer method type arguments from supported call
arguments; callers can also supply them explicitly. Constraints check whether the
chosen arguments are valid, rather than selecting a different runtime type on the
caller's behalf. Constructor inference and advanced inference cases have their own
compiler limits; an explicit construction such as `ArrayList<string>()` is clear.

Generic arguments are retained in metadata and runtime type identity. Two closed
constructions of the same declaration with different arguments are different types.
An open definition may be inspected without pretending it is an instantiable closed
type. Partially substituted signatures preserve unresolved components.

## Constraints describe what a body may rely on

Raven's neoCLR target carries constraints into native metadata. Reference-type,
value-type, constructor and nominal class/interface bounds restrict admissible
arguments. A nominal bound lets a body use the supported members of that contract.
For example, this declaration is drawn from the [imported constraint tests](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/imported-special-constraints/raven/Library.rvn):

```raven
public open class ReferenceBox<T> where T: class {
    private var value: T
    init(value: T) {
        self.value = value
    }
    func Get() -> T => value
}
```

Runtime construction and generic call resolution also validate constraints; metadata
import must preserve them across assembly boundaries. Constraints do not promise
that every .NET generic operation or constraint combination is implemented.

### Require a struct implementer

> **Preview availability** — Receiver constraints require a matching development Raven compiler and neoCLR runtime.

`where Self: struct` applies to the type implementing the interface. In this example, `E` can still be a value or reference type:

```raven
public interface ValueContract<E> where Self: struct {
}
```

A library can now accept any implementation of `ValueContract<int>` and pass it to a helper that requires a struct. The interface bound supplies that guarantee:

```raven
public func ForwardInt<T>(value: T) -> T where T: ValueContract<int> => RequireStruct<T>(value)
```

The [three-assembly example](https://github.com/marinasundstrom/neoCLR/tree/main/docs/experiments/self-struct) derives `ReadingContract` from `ValueContract<int>` in a second library. An app implements it on the `Reading` struct and forwards `Reading(73)` through the imported function. Declaring the same interface on a class produces a diagnostic at the class declaration. Both the requirement and its inherited guarantee travel with the compiled library.

## Variance describes safe interface conversions

Declared `out` and `in` interface parameters support the qualified reference-only
variance profile. A producer can expose a wider reference view, while a consumer
can accept an appropriate narrower view. Value arguments require exact matching;
variance does not silently box values or make writable collections covariant.
Invariant wrappers remain boundaries, including mutable arrays and the `Result` contract. See the [variance design and validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/design/interface-variance.md)
for supported combinations and open reflection limits.

## Reflection and execution

Generic definitions retain parameter identities, constraints and declared member
signatures. Closed reflection substitutes the relevant owner and method arguments.
The runtime and native compilation paths materialize the concrete signatures and
storage they need; this is not a promise of the CLR's exact code-sharing strategy
or allocation/performance behavior. Open generic relationship/member queries and
native execution still have documented profile limits.

## Function types as generic arguments

On the neoCLR target, a type parameter can describe a whole callable signature. Library authors can use this to expose typed invocation and subscription APIs.

### Constrain a parameter to a function

`where T: func` requires a structural function type. Different arities and return
types can satisfy the constraint. It does not imply that every function returns
unit or that its parameters can be called directly from an open generic body.

`ReturnType<T>` projects the result type of a function-constrained parameter.
It remains an open type expression until substitution supplies enough information.
A partially constructed function can still contain generic components.

The typed reflection helper uses this capability: `FunctionReflection.Invoke<T>`
accepts a value of `T` and an `object?[]`, and its result is `ReturnType<T>`.
For example, a `(int, int) -> int` argument produces an `int` result. Nullable
reference arguments remain null and value arguments are boxed in the array.
Reflection validation failures use the runtime's existing terminal failure path;
handler faults propagate. Task results receive no special treatment.

### Materialize a whole method signature

A generic definition can declare `func name: T with args`. The name is ordinary;
`T` supplies the complete public signature when the containing type closes. The
implementation binds `args` as an owned `object?[]`, excluding the receiver.

The initial profile supports nonvirtual methods whose signature comes from a
function-constrained parameter of the declaring type. The open body must produce
`ReturnType<T>`; it cannot assume an arbitrary value or unit is valid for every T.
An explicit `default(ReturnType<T>)` is available for libraries that establish
their own result policy.

`MethodInfo.FunctionType: TypeInfo` exposes the authoritative signature type.
An open whole-signature declaration exposes its constrained parameter. Once closed,
it exposes a `FunctionTypeInfo`, and ordinary parameter/result reflection works.
Querying unresolved parameters or results fails rather than inventing an empty
parameter list. This differs from .NET's fixed generic method parameter-list shape.

### Library consumers

The separate experimental `Neo.Signals` extension uses these capabilities to expose
subscription-only `Signal<T>` properties while retaining a `SignalSource<T>` for
publishing. It accepts unit-returning handlers, preserves registration order and
returns disposable subscription handles. No event metadata is needed. Its eventual
inclusion in the runtime has not been decided.

The implementation currently pays for an argument array, boxing where needed and
reflection dispatch. JIT/AOT optimizations and richer signature constraints remain
future work. Completion, reactive errors and Task behavior belong to separate
library policies.

See [function types](../functions/), [introspection](../introspection/) and the
[design and validation record](https://github.com/marinasundstrom/neoCLR/blob/main/docs/design/generic-function-methods.md).
