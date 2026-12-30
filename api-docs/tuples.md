# Tuple

A tuple groups a fixed number of values in order.

Names are preserved in metadata and reflection but do not participate in positional
type compatibility. Use tuple syntax such as `(offset: int, length: int)` and values
such as `(2, 42)`. Access names or positional `Item1` / `Item2` aliases. Assignment
copies the tuple; reference elements preserve the referenced object identity.

## Range results

`System.Range.GetOffsetAndLength(length: int) -> (Offset: int, Length: int)` returns
the validated start offset and count. Negative lengths, reversed boundaries and
out-of-bounds ranges fault. `TryGetOffsetAndLength(length: int)` returns
`Result<(Offset: int, Length: int), InvalidRangeError>` with the same validation.

[All structural families](structural-types.md)

## Element names

Use `point.X` when the first element is named `X`. The positional name
`point.Item1` identifies the same value. Two tuples with the same element
types in the same order remain compatible when their names differ.

[TupleTypeInfo](xref:System.Introspection.TupleTypeInfo) exposes
`ElementTypes` and `ElementNames` in matching order. An unnamed element
gets its positional name, starting with `Item1`. Nested tuples have their
own `TupleTypeInfo`. See [introspection](introspection.md) for type lookup.
