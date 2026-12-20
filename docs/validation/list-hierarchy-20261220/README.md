# List hierarchy qualification

On macOS ARM64, stable Raven main rebuilt the System.Runtime project and compiled
the [collections sample](../../experiments/native-collections/Main.rvn) against
the rebuilt assembly. Both the interpreter and managed JIT printed
`collections passed` and exited successfully.

The sample exercises the concrete ToArrayList result, mutable and read-only
interface dispatch, insertions and removals at the start, middle and end,
replacement through MutableSequence, and independence from the source.
A List of strings is widened to a List of objects. Its range accepts a new
object in the copied array and the original list retains its string.

A negative compilation rejected Add and directional assignment on List, RemoveAt
on MutableSequence, and the removed ToMutableList extension. The native JSON
sample also compiled and passed on the interpreter, including deserialization
into MutableList and mutation through that interface.

The same sample passed on both engines after the hash materializer rename.
It assigns both ToHashMap overloads and ToHashSet to their concrete types and
supplies ordinal or ordinal-ignore-case comparers. Running the duplicate-pairs
and duplicate-selectors fixtures with ToHashMap on each engine printed one
disposal marker and reported the duplicate-key fault. RavenDoc regenerated the
new member pages and the API snapshot check passed.

## Concrete materializers and default equality

With ToSequence, ToSet and both ToMap overloads removed, the migrated collections
sample passed again on the macOS ARM64 interpreter and managed JIT. Coverage
includes omitted, null and explicit comparers, canonical versus ordinal string
equality, typed class equality and hashing, reference identity, repeated NaNs,
signed zero, and null equality and hashing. Both engines disposed the iterator
once before faulting on duplicate keys in the pair and selector projections.
A separate compilation attempted all four removed calls and produced four
missing-member diagnostics. The refreshed API reference includes the default
comparer factory and optional parameter signatures.


## ImmutableList

The source-built System.Runtime and collections sample passed on the macOS ARM64
interpreter and managed JIT. The sample branched from an existing version,
inserted and removed at the start, middle and end, replaced an element, and
enumerated a retained version. It checked independent source and range storage,
shared reference elements, a covariant List view, single-pass materialization,
and transitions between empty and singleton lists.
Separate invocations on both engines confirmed that negative and past-end
insertions, replacement at Count, and removal from an empty list each fault.
The regenerated API reference contains the concrete type, all four edit methods
and the ToImmutableList extension.

## FrozenList

The source-built collections sample passed on the macOS ARM64 interpreter and
managed JIT. An instrumented source confirmed one enumeration and one disposal.
The sample checked order, duplicates, empty and singleton inputs, shallow element
sharing, reuse of a frozen instance and independent range copies through a widened
List view. Mutating a source array or removing an item from a source ArrayList
left the frozen list’s membership intact. A separate compilation rejected index
assignment, Add and SetItem on FrozenList.

## FrozenSet

On macOS ARM64, both interpreter and JIT ran the source-built collections
sample. It checked empty input, source isolation, collision chains, comparer
selection including null, retention of the first equal value, enumeration and
single-pass iterator disposal. Re-freezing with default equality checked that
the source set's case-insensitive comparer was not inherited. The generated
reference includes FrozenSet, its three read members and ToFrozenSet.
