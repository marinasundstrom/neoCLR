---
title: NullableAttribute
---
# NullableAttribute (development)

`System.Runtime.CompilerServices.NullableAttribute` is a compiler metadata marker
in `System.Runtime`. It derives from `System.Attribute`. Ordinary Raven classes are
sealed by default. Applications should use nullable type annotations rather than
apply this attribute directly.

## Constructors

```raven
init(value: byte)
init(value: byte[])
```

The scalar constructor creates a one-element array containing `value`. The array
constructor retains the supplied array without copying it. Neither constructor
validates flag values. Metadata readers separately validate supported annotations.

## NullableFlags

```raven
readonly field NullableFlags: byte[]
```

The public field reference is readonly; array elements remain mutable. Mutating a
supplied array is observable through `NullableFlags`. Standard nullable transform
values are 0 (oblivious), 1 (nonnullable), and 2 (nullable). The attribute adds no
runtime null checks and does not replace `Optional<T>`.

## Metadata and usage

The marker applies to classes, properties, fields, events, parameters, return values
and generic parameters, with inheritance disabled and multiple uses disabled.
Extended CLI stores ordinary CustomAttribute records and local MethodDef constructors
when the core owns the declaration; external cores use MemberRefs.

This follows the [.NET marker contract](https://github.com/dotnet/runtime/blob/main/src/libraries/System.Private.CoreLib/src/System/Runtime/CompilerServices/NullableAttribute.cs).
The checked-in native rendered archive predates this declaration; this manual entry
covers the type and all three public members until full-core reference regeneration.
The CLI documentation reference includes the matching public type and signatures.
