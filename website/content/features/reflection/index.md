# Reflection

The [reflection sample](/samples/reflection-members.rvn) constructs a `Model`
with a count of 17 and calls its `Add` method with 25. The application discovers
the constructor and method from their descriptions at runtime.

## Construct and invoke

Start with `typeof(Model).GetConstructors()`. The sample finds one public
instance constructor and checks that its single parameter is an `int`.
Reading these descriptions leaves the constructor unexecuted.
[Discover types and members](/features/introspection/)

```raven
{{REFLECTION_CONSTRUCTION_SAMPLE}}
```

`CreateInstance<Model>(17)` executes the constructor. The sample’s `Method`
helper finds a descriptor by name. Passing `25` to `Add` on the constructed instance returns the boxed integer `42`. For a parameter declared as `int | bool`, call `InvokeValues` and pack its argument with `Value.From<int | bool>`. The static method `Twice` needs no
instance, so its receiver is `null`.

## Read and write members

```raven
{{REFLECTION_FIELD_SAMPLE}}
```

Setting `Count` changes the instance itself. Reading it back with `GetValue` returns the boxed integer `41`. For a structural field or property, use `GetExactValue` and `SetExactValue` to preserve its declared type. Reading or writing a property calls its
getter or setter and can execute application code.

## Explicit failures

The return type follows the operation. For example, `PropertyReadError` can
identify a missing getter or an invalid receiver. `PropertyWriteError` can
also reject the supplied value. Invoking a selected constructor reports
`ConstructorInvocationError`. Ambiguity belongs to constructor search.

| Attempt in the sample | Failure |
| --- | --- |
| Call `Add` with a null receiver | `InvalidReceiver` |
| Pass a string where `Add` requires an integer | `InvalidArguments` |
| Assign a string to the integer field | `FieldWriteError.InvalidValue` |
| Write to the readonly field or read the private field | `AccessDenied` |

For an `int | bool` field or property, declare `let answer: int | bool = 42` and call `choice.SetExactValue(model, answer)`. The carrier returned by `GetExactValue` retains the union type, so extracting the union also recovers its active integer.

A descriptor can reveal a private field without granting permission to read
it. Constructor selection accepts exact scalar types or assignable references.
An unsupported conversion fails before invocation. Faults inside the target
remain terminal. Both engines support the method and constructor-search examples above. For JIT execution, retain `constructors` and `invokeMethods` on the types used by the application.
[Reflection contract and supported types](/docs/reflection.html) ·
[Retaining metadata for native execution](/features/native-compilation/#retain-metadata-used-dynamically)

<a id="development-case-preparing-union-constructors-for-routes"></a>

## Case: preparing union constructors for routes

Read route attributes and select constructors at startup, then keep those descriptors
for the server lifetime. The tested `ItemRouteFactory` finds the `/items/{id}` case,
checks its Int32 payload and retains both its case and union carrier constructors.
Each request can construct an ordinary union and dispatch with `match`:

```raven
{{UNION_CONSTRUCTION_SAMPLE}}
```

`ConstructorInfo.Invoke` executes the exact retained constructor and returns the constructed object. For `InvokeValues`, pack arguments with `Value.From<T>` using the declared parameter type. The sample uses `Invoke` to pass the constructed case object to the carrier constructor. Nongeneric value
records, including admitted union cases and carriers, are supported through this
extension. Access and argument checks run on every invocation; discovery and overload
selection do not. TypeInfo activation keeps its reference-class-only contract.

The [downloadable cases](../../samples/http-json.zip) include `union-construction`
with preparation, repeated construction and rejection checks. The [attributed HTTP case](/cases/http-server/#case-attributed-item-routes)
combines this execution support with startup schema validation and cached route bindings.
See [constructor execution](xref:System.Runtime.Reflection.ConstructorReflectionExtensions)
for signatures and limitations.

<a id="development-fields-and-type-initialization"></a>

## Fields and type initialization

Inspect `IsInitOnly`, `IsLiteral` and `ConstantValue` to distinguish readonly
fields and constants. Inspecting `TypeInitializer` does not run it. Accessing a
public static field uses the normal initialization guards.
[Field and initializer contracts](/docs/reflection.html#fields-and-type-initializers-development)

<a id="development-dynamic-arrays"></a>

## Dynamic arrays

`ArrayReflection` lets an object mapper read a vector’s length and boxed
elements or construct a vector from a runtime array description. Check the
supported element types before using this path. [Array reflection limits](/docs/reflection.html#dynamic-managed-arrays-development-2026-10-07)

> **Preview availability** — Use matching development libraries for these reflection examples.
