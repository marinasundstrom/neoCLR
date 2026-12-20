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
