# Nominal callable types on neoCLR

The experiment uses two arithmetic operations with the same function signature.
A consumer chooses the operation type when assigning a lambda or function value.
That choice determines which overload accepts the value.

```raven
let plus: Adder<int> = (left, right) => left + right
let sum = plus(6, 7)
let kind = Kind(plus)
```

Open `Main.rvn` for the consumer and `Operations.rvn` for the two pairs of
overloads. The fixture builds a private System.Runtime that defines Adder and Multiplier beside
the platform Number interface. The arithmetic library and the consumer compile
separately. Native emission of a new type with a constraint owned by another
assembly remains a separate packaging limitation.

Each declaration has its own native TypeDef. Its `callable_signature` contains
the structural function type in the declaration's generic scope. Boxing an
`Adder<int>` preserves the constructed nominal identity. Casting it back
recovers a callable with the same target. In guest code, inspect
`NominalTypeInfo.CallableSignature` to obtain the closed function signature.
Pass the original box and an `Object?[]` to `FunctionReflection.Invoke` for
a checked dynamic call. The consumer checks a successful sum and the
`InvalidArguments` failure for a string in the first argument.
A function-valued field alone does not make an ordinary type callable.

With the matching Raven compiler and development SDK, run the fixture with
`python3 verify.py --sdk SDK_DIRECTORY --compiler PATH_TO_RVNC_DLL`.

The [RequestDelegate experiment](request/README.md) applies the same syntax
to a non-generic request handler in a separately compiled Neo.Web assembly.

The fixture also checks the compiler diagnostics for an ambiguous bare lambda,
assignment between the two nominal types and a string argument that violates
the Number constraint. Pass `--hover-probe PATH_TO_HOVERPROBE_DLL` to check the
definition, imported type references and a local value against those same
assemblies.

## Parameter, return and constraint rules

A parameter or return type can supply the nominal target for a compatible
structural function. The target fixes the identity. A nominal value passes
directly to a parameter of its own type. Converting between two nominal
declarations, or returning a nominal value where a structural function is
expected, requires the caller to choose a new binding explicitly. For example,
`(x, y) => plus(x, y)` supplies a structural callback for an existing API.

The current native `where F: func` constraint admits structural functions.
An inferred nominal type argument fails with RAV0320. A constraint checks the
inferred type itself and does not apply the conversions available in parameter
or return positions. A signature-shaped bound such as `where F: (int, int) -> int`
and a bound on a concrete callable such as `where F: Adder<int>` are outside
the native emitter's supported constraint forms.

For a future extension of `func`, the invocation signature on the native
declaration supplies evidence of callability. In that design, binding
`F = Adder<int>` would preserve the type argument and `ReturnType<F>` would
resolve to `int`. The category alone would still leave arity and argument types
unknown in a generic body.
