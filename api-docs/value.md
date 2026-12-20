# System.Runtime.Value — development

`Value` transports one complete runtime-typed value without requiring Object
inheritance. Ordinary object references remain implicit. Packing a reference
preserves its existing identity; packing a value copies it. The carrier introduces
no public box identity or mutable payload location.

## Members

- `Value.From<T>(value: T) -> Value`: explicitly pack the complete value as T.
- `Type: System.Introspection.TypeInfo`: the exact represented type, including a
  union, tuple or intersection view. It is not the active alternative or an object's
  concrete allocation type.
- `Is<T>() -> bool`: exact represented-type identity test.
- `TryGet<T>() -> Optional<T>`: Some containing a copy on an exact match, otherwise
  None. Typed null is a payload, not absence of a carrier.

Raven's neoCLR target also permits `(T)value` for checked extraction. A mismatch
terminates with a runtime fault; use TryGet when a mismatch is recoverable. This
conversion does not perform numeric coercion, reference downcasts or active-union
projection. First extract the represented type, then use its ordinary conversions.
Explicit casts exclude Void and borrowed/pointer targets; generic APIs support unit.
There are no implicit conversions to Value. Use From to pack, including when explicit
nesting is intended: `From<Value>`(existing) stores another carrier. Ordinary assignment
and a cast from Value to Value preserve the existing carrier unchanged.

A structural union containing 42 remains a union after packing: `Is<int>()` is false;
`Is<int | bool>()` is true when that is its declared type. Tuples retain their ordered
shape. Intersections preserve their declared view and underlying reference identity.
Nominal types retain declaration identity even when their fields have equal shapes.

## Storage and limits

The default Value represents unit/Void, allowing generic containers to initialize
inactive payload storage. It is equivalent to explicitly packing unit. A typed null
is a distinct represented value. Erasure cannot extend a borrowed lifetime; borrowed memory and
frame-backed references are rejected. This is owned transport, not reflection ref/out
or mutation of the caller's variable. Changing an extracted copy does not update the
carrier. Mutating an extracted object reference affects that same object normally.

The native reference profile keeps existing primitive/string transport and allocates
private immutable snapshots for admitted composite payloads. Snapshot sharing is
not observable: extraction copies value fields, and reference fields preserve identity.
Allocation can fail; this API makes no allocation-free or performance promise. Native
storage limits and supported structural shapes still apply. Arbitrary unmanaged
pointer payloads and borrowed/native ABI interoperability are not qualified here.
Compilation-local tags and private layouts are not a public ABI.

Introspection and Reflection still use their existing Object-based execution APIs.
Their migration and dynamic binding are subsequent slices. The sample is
[`samples/structural-values`](../samples/structural-values/README.md).

The generated reference may list inherited Object members through the compiler's
nominal projection. Object boxing and Object-method dispatch for the carrier are
not qualified by this facade; `Type` is the supported payload-type query.
