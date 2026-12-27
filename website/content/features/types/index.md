# Reference types and value types

If two values contain the same numbers, when are they equal? And if they are
equal, do they refer to the same object? The `Plain` sample lets you observe
the difference.

## A small value, with an optional Object view

```raven
{{STRUCT_DEFAULT_DECLARATION}}
```

The sample constructs two values, then assigns each one to an `Object` variable:

```raven
{{STRUCT_DEFAULT_USAGE}}
```

| Expression | Result | What it compares |
| --- | --- | --- |
| `first.Equals(second)` | `true` | Both `Plain` values have the same type and field values. |
| `boxed.Equals(another)` | `true` | Boxing preserves the values used by `Equals`. |
| `Object.ReferenceEquals(boxed, another)` | `false` | Each assignment created a separate box. |

Equal values have equal hash codes. A hash code alone cannot establish
equality or serve as a persistent identifier. [Complete struct sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/struct-defaults/Program.rvn)

## Allocation follows storage and lifetime

Assigning a struct copies its fields. Assigning a class reference gives both
variables access to the same object. Choose a struct for independently copied
values and a class when shared identity matters.

A struct can be stored in a register, local, array element, object field or
box. If a field holds a reference, copying the struct copies that reference.
For example, copying a `Memory<T>` view keeps access to the same underlying
storage. [Memory views and ownership](/features/memory/) · [Object equality contracts](/docs/objects.html)

## Records express compiler-generated behavior

A record class has reference semantics for assignment, and a record struct has
value semantics. Raven supplies record equality for supported components.
Ordinary structs also have default field-based equality. Defining a custom
`Equals(Object)` requires a consistent `GetHashCode()`. String fields use the
platform’s canonical Unicode equality. [Record examples](/raven/#record-values) ·
[String comparison](/features/strings/#index-slice-and-compare)

<a id="boolean-callbacks-development"></a>

## Boolean callbacks

Import `System.*` for `OnTrue` and `OnFalse`. Each runs a parameterless
action once if the value matches, then returns the original boolean.
The [sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/boolean-callbacks/Main.rvn)
reports success without evaluating the check twice.

```raven
func Report(code: int) -> bool {
    return CheckStatus(code).OnTrue(() => WriteLine("Status OK"))
}
```

<a id="development-coverage"></a>

## Numeric equality and display

> **Preview availability** — The numeric and Boolean callback examples use the development libraries.

Numeric values retain their type when boxed. Use each type’s equality and
formatting contracts when comparing or displaying values. `Decimal` compares
by numeric value while preserving its scale for display. Converting a finite
decimal to `Single` or `Double` rounds directly to the chosen binary precision.
The reverse conversions report nonfinite input or overflow as typed failures.
[Numeric reference](/docs/text-numbers.html) · [Enum parsing](/docs/reference-support.html#enum-parsing-development)

## Generic capabilities

A generic constraint tells a caller which operations the type supports.
Default struct equality alone does not declare `EquatableTo<T>` or generate
equality operators. See [generics](/features/generics/) for the contracts a
generic function can rely on.
