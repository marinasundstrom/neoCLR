# Interfaces

Use an interface to say what a caller needs from a value. In neoCLR,
`List<T>` is the contract for a counted sequence with indexed access.
Construct an `ArrayList<T>` when you need to add items, then pass it to code
that only needs to read them.

```raven
func Latest(titles: List<string>) -> string => titles[^1]

let drafts = ArrayList<string>()
drafts.Add("Field notes")
let title = Latest(drafts)
```

`Latest` reads the last title, `"Field notes"`. It also accepts a nonempty
`FrozenList<string>`. For a caller that needs to add or remove items,
accept `MutableList<T>`. That interface extends `List<T>`, and
`ArrayList<T>` implements it. The same array list can therefore cross one API
boundary as a `List<T>` and another as a `MutableList<T>`. A frozen list
shares the read contract without deriving from `ArrayList<T>`.

As in .NET, an interface can supply default behavior. For example, a counter
that implements `Read()` can use the interface’s `Twice()` method, which calls
`Read()` twice. Raven targeting neoCLR also lets a generic bound express
relationships between types, a use familiar from Rust traits.
[Runnable counter example](https://github.com/marinasundstrom/neoCLR/blob/main/examples/source/default-interfaces.neo)

<a id="for-readers-coming-from-rust-or-net"></a>

## Self

`Self` names the implementing type. In the numeric interface
`AdditionOperators`, one signature ties both operands and the result together.

```raven
static func +(left: Self, right: Self) -> Self
```

For `Int32`, the operation takes two `Int32` values and returns an `Int32`.
A generic algorithm can require just this addition contract. The implementing
type is already available as `Self` inside the interface. An interface can
also constrain its implementers with a clause such as `where Self: struct`.
[Numeric capabilities](../../raven/#generics-and-numeric-capabilities) · [Struct implementer example](../generics/#require-a-struct-implementer)

<a id="who-chooses-the-type"></a>
<a id="using-the-contract-in-generic-code"></a>

## Associated types

How can a generic configuration reader tell its caller exactly which parse
errors to handle? `Parsable` declares an **associated type** with
`type ParseError`. Each parser supplies its own binding, shared by both
`Parse` overloads. Here is the culture-aware signature.

```raven
static func Parse(text: string, culture: Globalization.Culture) -> Result<Self, Self::ParseError>
```

The implementing type determines the whole return type.

| Implementing type (`Self`) | Error chosen by its implementation (`Self::ParseError`) | Return type of `Parse` |
| --- | --- | --- |
| `Date` | `DateTimeParseError` | `Result<Date, DateTimeParseError>` |
| `byte` | `NumberParseError` | `Result<byte, NumberParseError>` |

Inside the interface, the error is spelled `Self::ParseError`. In a reader
constrained by `where T: System.Parsable`, the same error is `T::ParseError`.
The reader can pass it to its caller without a separate error type parameter.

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

Unions can supply associated types too. In `Result<T, E>`, `type Output = T`
names the value that `?` extracts from `Ok`, and `type Residual = E` names
the error it propagates from `Failure`. `Optional<T>` implements the same
`Propagatable` interface with a unit residual because `None` has no payload.

A contract can name several types. `FallibleIterator` supplies both `Item`
and `Error`. A filter can skip empty lines while preserving the original read
error and the distinction between an item and end of input. [Line filter sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/fallible-lines)

## Built-in interfaces

| When you need to… | Use | What the contract provides |
| --- | --- | --- |
| Order queued work | `Comparer<T>` | `Compare(left, right)` determines which priority comes first. |
| Look up a key in a hash collection | `EqualityComparer<T>` | `Equals` and `GetHashCode` define one policy. Equal keys must have equal hashes. |
| Release a resource | `Disposable` | `Dispose()` lets the caller release the resource through a common interface. |
| Parse a setting | `Parsable` | Both `Parse` overloads produce a value of the implementing type or its specific parse error. |
| Read items from a source that can fail | `FallibleIterator` | `Next()` distinguishes an item, clean exhaustion, and a typed failure. |
