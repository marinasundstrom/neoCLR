# Function types

A function parameter lets the caller choose what happens to a value. In the
callback sample, both `AddOne` and `Double` take an integer and return an
integer. The same `Apply` function can call either one.

<a id="delegates-evolved"></a>

## Pass behavior by its signature

```raven
{{FUNCTION_OPERATIONS}}
```

```raven
{{FUNCTION_BINDINGS}}
```

`Apply(first, 41)` adds one. `Apply(second, 21)` doubles its input. Both
produce 42. The type `(int) -> int` describes how to call the function.
[Complete callback sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/function-types/Callbacks.rvn)

## Give a function signature a name and identity

> **Development API**

Use a `type` declaration when two operations have the same signature and an
API needs to distinguish them. A target type supplies the lambda parameter
types. Call the resulting value with ordinary function syntax.

```raven
type Adder<T> = (left: T, right: T) -> T where T : Number

let plus: Adder<int> = (left, right) => left + right
let sum = plus(6, 7)
```

Here `sum` is 13. An existing `(int, int) -> int` function value can also be
assigned to `Adder<int>`. If an API overloads on `Adder<int>` and
`Multiplier<int>`, passing `plus` selects the addition overload. Passing a bare
lambda that fits both signatures is ambiguous. Boxing preserves the chosen type.
Use `NominalTypeInfo.CallableSignature` to inspect its invocation signature.
[Callable declaration and overload examples](https://github.com/marinasundstrom/neoCLR/tree/main/docs/experiments/nominal-callables)

## Value bindings and target inspection

A closure can retain a reference to an object and update its state. In the
[Boolean callback sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/boolean-callbacks/Main.rvn),
the binding `let calls = Calls()` stays fixed. The callbacks increment
`calls.Matches` or `calls.Misses`. After one successful and one failed status
check, both counts are one.

A bound method retains the instance it was taken from. For example, `left.Echo`
calls the method on `left`, and `right.Echo` calls it on `right`.

> **Compiler availability** — The native compiler accepts the captured object above. It rejects the full callback fixture’s `MakeCounter`, which captures and reassigns a local integer.

## Value identity and runtime representation

Two bindings compare equal when they refer to the same closed target and
receiver. The two `Echo` bindings have the same method description but
different receivers. A mutable capture changing its count does not change
the binding’s identity. An `Object` view retains the function and can be
cast back to its matching signature.

## Inspect the shape

`typeof((int) -> int)` describes the shared parameter and return types.
`first.Function` describes the bound target, named `AddOne` in the sample.
A framework can inspect such a target when registering a callback.
[Function API and execution limits](/docs/functions.html) · [Introspection](/features/introspection/)

> **Preview availability** — The function metadata and invocation examples use a matching development compiler and runtime.

<a id="function-kind-constraints-development"></a>

### Function-kind constraints

On neoCLR, `where T: func` lets generic code accept a structural function
and inspect its target. The constraint alone supplies no parameter list for
calling it. Neo.Web uses this distinction when it registers an endpoint.
[Endpoint registration](/features/neo-web/)

<a id="provisional-dynamic-invocation-development"></a>

### Provisional dynamic invocation

When the signature is known only at runtime, `FunctionReflection.Invoke`
checks the receiver and arguments and returns `Result<Object?, ReflectionError>`.
A successful scalar result is boxed, and a no-result call returns null. Use
ordinary typed calls such as `Apply` when the signature is known.

### Function type patterns

`if obj is () -> T { }` tests a signature using an in-scope generic parameter.
A match arm `() -> T callback => callback()` captures and invokes the function.
Native `typeof` and `TypeInfo.IsInstanceOfType` use the same exact signature
relationship, including closed generic arguments. Null and mismatched signatures
do not match. The shared Raven syntax also works on .NET using standard delegates.

Functions can be arguments and results of other functions. Reflective invocation
preserves their signature identity; native metadata retention still determines
which reflective member queries are available.

<a id="callback-overload-inference-development"></a>

### Callback overload inference

The neoCLR compiler compares declared structural callback signatures when generic
overloads accept the same constructed callback type. A function returning
`Task<T>` selects Task.Run's async-unwrapping overload without an explicit result
type, matching ordinary .NET delegate selection. Conflicting specificity remains
ambiguous. See the [compiler qualification](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/task-overload-20261028/README.md).

## Generic capabilities

See [Generics](../generics/) for type parameters, function constraints,
return-type projection and methods whose whole signature materializes from a
function-constrained generic argument.
