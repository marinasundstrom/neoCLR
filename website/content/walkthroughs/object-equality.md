# Compare identity and equality

Two keys can represent the same number even when they are separate objects.
Use the [object equality sample](https://github.com/marinasundstrom/neoCLR/tree/1cd0ac8af8843328831308a6cfa230d67cece607/docs/experiments/object-equality) to decide when
to compare references and when to compare values.

## 1. Compare two names for one object

Open `object-equality/Main.rvn`. In `Main`, `let alias = cell` gives a
second name to one cell. Setting `alias.Number = 2` changes the cell reached
through either name. `Object.ReferenceEquals(cell, alias)` returns true.
Constructing another `Cell(2)` gives a distinct object, even though its
number matches. [ReferenceEquals](/docs/api/System/Object/method_ReferenceEquals.html)

## 2. Compare two keys with the same number

Find `let first = Key(42)` and `let second = Key(42)`. Reference equality
returns false. Now read the overrides on `Key`: `Equals` compares the number
and `GetHashCode` uses that same number. These keys compare equal and have
equal hashes. [Object equality contracts](/docs/objects.html#identity-equality-and-hashing-development)

## 3. Check the observations

The expected output in `expected.txt` includes these consecutive lines:

```text
Equal keys remain distinct objects
An override supplies key equality
Equal keys supply equal hashes
```

If you have the September 24 bridge snapshot (neoCLR `1cd0ac8`, Raven `02a292a`), set `NeoCLRRoot` to the bundle directory. From `docs/experiments` in the linked revision, run:

```sh
python3 object-equality/verify.py --toolchain-root "$NeoCLRRoot"
```

On success the verifier prints `Object identity, class equality and hash sample passed`.
