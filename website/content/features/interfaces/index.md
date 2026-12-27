# Interfaces

An interface is a named contract that describes what a type can do. A class or
struct declares that it implements the interface. A caller can then ask for
the interface and use any implementation. For example, a priority queue needs
a way to compare two priorities. It can accept a `Comparer<int>` without knowing
how the caller decides which priority comes first.

## Contracts and shared behavior

neoCLR starts from a familiar .NET principle: accept the smallest contract
that gives the caller the operations it needs. An interface can also carry
behavior. A method with a default implementation can call other members of
the interface. For example, a readable counter can supply `Read()` and inherit
a `Twice()` method that adds two readings. The counter owns its state. The
interface supplies the reusable operation. C# interfaces also support default
implementations. [Runnable counter example](https://github.com/marinasundstrom/neoCLR/blob/main/examples/source/default-interfaces.neo) · [C# interfaces](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/interface)

neoCLR also uses interfaces the way Rust uses traits: to express capabilities
a generic algorithm requires, share behavior, and name types chosen by an
implementation. An algorithm that only adds values can require
`AdditionOperators`. A type can then participate by supplying addition, even
if it has no meaningful ordering. Raven uses neoCLR’s rules for interface
inheritance and method dispatch. [Numeric capabilities](../../raven/#generics-and-numeric-capabilities) · [Rust traits](https://doc.rust-lang.org/book/ch10-02-traits.html)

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

## Self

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

### Associated types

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

`Self` means the implementing type. `Date` binds `ParseError` to
`DateTimeParseError`. The numeric types bind it to `NumberParseError`. A generic
reader uses `T::ParseError` to pass that choice on to its caller:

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

<a id="for-readers-coming-from-rust-or-net"></a>

Native `Self` and associated types in these examples belong to Raven’s neoCLR
target.
