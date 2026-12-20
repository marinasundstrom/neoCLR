---
uid: T:System.Guid
---
## Development GUID/UUID contract

An immutable 128-bit identifier with OS-backed UUIDv4 and timestamp-based UUIDv7 generation, N/D/B/P parsing
and formatting, value equality and unsigned ordering. Byte arrays default to .NET
Guid order; select `bigEndian: true` for RFC network order. Parsing returns a typed
Result; invalid constructor lengths, unsupported formats and random-provider
failure are terminal. X format remains unimplemented.

`CreateVersion7()` uses the system clock; `CreateVersion7(timestamp: Instant)`
uses explicit absolute time. UUIDv7 stores unsigned 48-bit Unix milliseconds with
74 random bits. Negative or oversized instants fault; sub-millisecond ticks are
discarded. Same-millisecond calls and clock rollback have no monotonic guarantee.

See the [complete member and encoding contract](/docs/guid.html).

### Equality operator reference

`static func ==(left: Guid, right: Guid) -> bool` compares all 128 bits.
`static func !=(left: Guid, right: Guid) -> bool` negates that equality.
Neither operation fails or depends on culture. The current renderer maps both
operators to one filename and retains only the inequality signature on its member
page; this type-level reference preserves the equality signature until that
RavenDoc route collision is repaired.
