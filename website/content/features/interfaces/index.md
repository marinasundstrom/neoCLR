# Interfaces and associated types

A priority queue accepts a `Comparer<int>` because it needs one operation on
priorities, `Compare(left, right)`. Its caller can pass a class that implements
the interface or use `Comparer.Create<int>` to adapt a lambda. The queue keeps
the same ordering policy whichever implementation the caller selects.
[See the priority queue example](../collections/#priority-ordering).

## Who chooses the type?

An interface can describe relationships between types as well as operations. In
Raven targeting neoCLR, `Self` means the type implementing the interface. An
associated type is a named type that the implementation supplies as part of
that contract. A parsing interface uses both:

```raven
public interface Parsable {
    type ParseError

    static func Parse(text: string) -> Result<Self, Self::ParseError>
    static func Parse(text: string, culture: Globalization.Culture) -> Result<Self, Self::ParseError>
}
```

`Date` declares `type ParseError = DateTimeParseError`. The numeric types bind
the same requirement to `NumberParseError`. Both overloads on a given type
therefore agree about what parsing returns and which failures the caller can
handle.

An interface can also constrain the implementing type. For example,
`where Self: struct` permits value types to implement the contract. That bound
applies to the implementer independently of any type arguments the caller
supplies. [See the constrained interface example](../generics/).

## Using the contract in generic code

```raven
public func Read<T>(text: string, fallback: T) -> Result<T, T::ParseError> where T: System.Parsable {
    return T.Parse(text)
}
```

The fallback supplies the type for inference. With a `Date` fallback, the caller
gets a `Result<Date, DateTimeParseError>`; with a byte fallback, it gets a
`Result<byte, NumberParseError>`. Here `T::ParseError` names the type chosen by
`T`’s implementation of `Parsable`. The reader can live in a compiled library
and the application can choose `T` later.
[See the configuration reader and its callers](../generics/#generic-parsing-development).

The same idea applies beyond errors. A `FallibleIterator` supplies both `Item`
and `Error`. Its `Next()` returns `Result<Optional<Self::Item>, Self::Error>`,
so an adapter can filter items and preserve the source’s error type. An empty
successful result still means exhaustion. [See the line-filter sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/fallible-lines).

## For readers coming from Rust or .NET

Rust’s `Iterator::Item` illustrates the same choice: the iterator implementation
determines the item type. The analogy concerns associated types. In neoCLR,
a struct or class declares an interface in its type declaration, and the
interface also participates in neoCLR’s inheritance and dispatch rules.
[Rust’s associated type example](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html#specifying-placeholder-types-in-trait-definitions-with-associated-types).

Native `Self` and associated-type projection in these examples belong to Raven’s
neoCLR target. On the .NET target, write contracts using the generic parameters
exposed by the .NET library.
