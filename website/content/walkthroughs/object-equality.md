# Compare identity and equality

Two keys can represent the same number even when they are separate objects.
If you use an object as a map key, decide whether another object with
the same contents should find the same entry. Follow the examples below
or [download the sample](/samples/object-equality.zip) and open `object-equality/Main.rvn`. With the development SDK on your path, run `neo run` from the extracted `object-equality` directory. Its `raven.toml` selects `Main.rvn`. Compare the output with step 3 below.

## 1. Compare two names for one object

In `Main`, `let alias = cell` gives a second name to one cell. Setting `alias.Number = 2` changes the cell reached
through either name. `Object.ReferenceEquals(cell, alias)` returns true.
Constructing another `Cell(2)` gives a distinct object, even though its
number matches. [ReferenceEquals](/docs/api/System/Object/method_ReferenceEquals.html)

## 2. Compare two keys with the same number

`Main` creates two separate keys.

```raven
{{OBJECT_KEYS}}
```

`Object.ReferenceEquals(first, second)` returns `false`. The `Key` class
overrides `Equals` to compare the numbers and `GetHashCode` to return the
number. The two keys compare equal and have the same hash.

## 3. Check the observations

The sample prints these lines after checking the keys.

```text
{{OBJECT_OUTCOMES}}
```

Try changing only the second key to `Key(43)`. The identity check still
passes. The equality check fails because the numbers now differ.
[Equality and hashing](/docs/objects.html#identity-equality-and-hashing-development)
