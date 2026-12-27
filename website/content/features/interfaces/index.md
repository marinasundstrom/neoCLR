# Interfaces

An interface is a **contract**. It describes the operations available to a caller,
including the arguments each method takes and the value it returns. A
class or struct that declares it supports the contract is an **implementing
type**. Its code provides the **implementation**.

You cannot instantiate an interface on its own. You can construct a concrete
type and use the resulting value through the interface:

```raven
let ordering: Comparer<int> = FunctionComparer<int>((left, right) => right.CompareTo(left))
```

Here `FunctionComparer<int>(...)` creates the object. The declared type of
`ordering` is `Comparer<int>`, so a priority queue can call
`ordering.Compare(left, right)` without knowing which class performs the
comparison. `Comparer.Create<int>(...)` is a factory that does this wrapping
for the caller.

## Contracts and shared behavior

As in .NET, an API can accept an interface and call its members without
knowing the concrete type. An interface method can also have a default
implementation. In the counter example, the counter implements `Read()` and
the interface defines `Twice()` by calling `Read()` twice. Code using the
counter through the interface can call either method. The default implementation of
`Twice()` runs on that same counter instance. [Runnable counter example](https://github.com/marinasundstrom/neoCLR/blob/main/examples/source/default-interfaces.neo) · [C# interfaces](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/interface)

A second use is to say which operations a generic algorithm needs. For
example, an algorithm that only adds values can require `AdditionOperators`.
A type can supply addition even if it has no meaningful ordering. Rust readers
may recognize this use of a trait bound. The examples below use Raven’s
interface syntax and the neoCLR class library. [Numeric capabilities](../../raven/#generics-and-numeric-capabilities) · [Rust traits](https://doc.rust-lang.org/book/ch10-02-traits.html)

## Built-in interfaces

| When you need to… | Use | What the contract provides |
| --- | --- | --- |
| Order queued work | `Comparer<T>` | `Compare(left, right)` determines which priority comes first. |
| Look up a key in a hash collection | `EqualityComparer<T>` | `Equals` and `GetHashCode` define one policy. Equal keys must have equal hashes. |
| Release a resource | `Disposable` | `Dispose()` lets the caller release the resource through a common interface. |
| Parse a setting | `Parsable` | Both `Parse` overloads produce a value of the implementing type or its specific parse error. |
| Read items from a source that can fail | `FallibleIterator` | `Next()` distinguishes an item, clean exhaustion, and a typed failure. |

### Supply an ordering policy

```raven
let highestFirst = Comparer.Create<int>((left, right) => right.CompareTo(left))
let work = PriorityArrayQueue<string, int>(highestFirst)
work.Enqueue("routine", 1)
work.Enqueue("urgent", 10)
work.Enqueue("follow-up", 5)
```

The queue serves `"urgent"`, `"follow-up"`, then `"routine"`. Reversing the
arguments to `CompareTo` puts larger numbers first. The same constructor also
accepts a class that implements `Comparer<int>`. [Priority queue sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/priority-queue)

<a id="for-readers-coming-from-rust-or-net"></a>

## Self

The `Self` and associated-type syntax below applies to Raven targeting neoCLR.

`Self` means the concrete type implementing the interface. Use it when an
operation takes or returns another value of that same type. For example,
`AdditionOperators` declares:

```raven
static func +(left: Self, right: Self) -> Self
```

For `Int32`, both operands and the result are `Int32`. Another numeric type
uses its own type in all three positions. One interface signature expresses
that relationship for every implementation. An interface can also require
`where Self: struct` when only a value type can fulfill its contract.
[Struct implementer example](../generics/#require-a-struct-implementer)

<a id="who-chooses-the-type"></a>
<a id="using-the-contract-in-generic-code"></a>

## Associated types

Suppose a configuration reader knows what type it needs to parse. How can it
tell its caller which error to handle? A date parser and a numeric parser
report different failures. Combining both sets of errors would ask a caller
reading a byte to handle date errors it could never receive.
Taking a separate error type parameter would make the reader carry a choice
the parser has already made.

An **associated type** gives that choice a name in the interface. `Parsable`
declares `type ParseError`, and each implementing type binds it once. Both
`Parse` overloads can then use it:

```raven
static func Parse(text: string, culture: Globalization.Culture) -> Result<Self, Self::ParseError>
```

For the culture-aware overload, these names resolve as follows:

| Implementing type (`Self`) | Error chosen by its implementation (`Self::ParseError`) | Return type of `Parse` |
| --- | --- | --- |
| `Date` | `DateTimeParseError` | `Result<Date, DateTimeParseError>` |
| `byte` | `NumberParseError` | `Result<byte, NumberParseError>` |

Inside the interface, `Self::ParseError` refers to its own requirement. In the
reader below, `T::ParseError` refers to the same requirement on the reader’s
type parameter `T`. The bound `where T: System.Parsable` is what lets the
reader use both `T.Parse` and `T::ParseError`.

```raven
func ReadSetting<T>(settings: Map<string, string>, key: string, fallback: T, culture: Culture) -> Result<T, T::ParseError> where T: System.Parsable {
    if settings.Find(key) is Some(let text) {
        return T.Parse(text, culture)
    }
    return Ok(fallback)
}
```

With a byte fallback of `3`, an absent setting returns `Ok(3)`. A setting
containing `"300"` returns `Failure(NumberParseError.Overflow)`. A date setting
uses the same reader and gives its caller the date parser’s error cases.
[Configuration parsing sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/parsable)

A contract can name several types. `FallibleIterator` supplies both `Item`
and `Error`. A filter can skip empty lines while preserving the original read
error and the distinction between an item and end of input. [Line filter sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/fallible-lines)
