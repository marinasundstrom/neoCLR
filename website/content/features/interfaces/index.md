# Interfaces and associated types

An interface is a named contract. It describes the operations a caller can use.
A class or struct declares that it implements the interface and supplies the
behavior. Code that accepts the interface can work with any implementation of
that contract.

## Choose a behavior at the call site

A priority queue needs to know which of two priorities comes first.
`Comparer<int>` provides that operation, `Compare(left, right)`. The queue
manages the items. The caller chooses the ordering:

```raven
let highestFirst = Comparer.Create<int>((left, right) => right.CompareTo(left))
let work = PriorityArrayQueue<string, int>(highestFirst)
work.Enqueue("routine", 1)
work.Enqueue("urgent", 10)
work.Enqueue("follow-up", 5)
```

The queue serves `"urgent"` first, then `"follow-up"` and `"routine"`.
Reversing the arguments to `CompareTo` puts the larger number
first. A class that implements `Comparer<int>` can supply a reusable ordering
policy through the same queue constructor. [Priority queue sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/priority-queue)

<a id="who-chooses-the-type"></a>

## Describe a relationship between types

An interface can also specify how its inputs and outputs relate. A parser
produces a value of the type doing the parsing. In Raven targeting neoCLR,
`Self` names that type. Each parser also chooses the error it reports.
The interface gives that choice a name, `ParseError`. This is an **associated
type**.

```raven
public interface Parsable {
    type ParseError

    static func Parse(text: string) -> Result<Self, Self::ParseError>
    static func Parse(text: string, culture: Globalization.Culture) -> Result<Self, Self::ParseError>
}
```

For `Date`, `Self` is `Date` and `Self::ParseError` is `DateTimeParseError`.
For `byte`, the result is `Result<byte, NumberParseError>`. Both overloads
preserve that choice, including the one that takes an explicit culture.

<a id="using-the-contract-in-generic-code"></a>

## Parse a setting and keep its specific error

A configuration reader can require `T` to implement `Parsable`. The bound
`where T: System.Parsable` lets it call `T.Parse`. In its return type,
`T::ParseError` carries the parser’s error through to the application.

```raven
func ReadSetting<T>(settings: Map<string, string>, key: string, fallback: T, culture: Culture) -> Result<T, T::ParseError> where T: System.Parsable {
    if settings.Find(key) is Some(let text) {
        return T.Parse(text, culture)
    }
    return Ok(fallback)
}
```

With a byte fallback of `3`, a missing setting returns `Ok(3)`. If the setting
contains `"300"`, the reader returns `Failure(NumberParseError.Overflow)`. The
application can tell the user that the value must fit in a byte. A date setting
uses the same reader and gives its caller the date parser’s error cases.
[Configuration parsing sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/parsable)

## Other uses

- **Iteration.** `FallibleIterator` declares two associated types, `Item` and
  `Error`. When a line filter skips an empty line, its caller still receives
  strings, can recognize end of input, and can handle the original read error.
  [Line filter sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/fallible-lines)
- **Combining capabilities.** The `Number` interface inherits comparison and
  arithmetic contracts. A generic algorithm that only adds values can require
  `AdditionOperators`. A caller can then supply a type that supports addition
  even if it has no meaningful ordering. [Numeric capabilities](../../raven/#generics-and-numeric-capabilities)
- **Constraints on the implementing type.** An interface can declare
  `where Self: struct` when its contract requires a value type. The bound also
  applies when generic code uses that interface as a constraint.
  [Struct implementer example](../generics/#require-a-struct-implementer)

<a id="for-readers-coming-from-rust-or-net"></a>

Rust readers may recognize the way an iterator implementation chooses its
`Item`. That is the shared idea behind associated types. For implementation,
inheritance and dispatch, Raven follows neoCLR’s interface rules. Native
`Self` and `T::ParseError` in these examples are neoCLR-target features.
[Rust’s associated type example](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html#specifying-placeholder-types-in-trait-definitions-with-associated-types)
