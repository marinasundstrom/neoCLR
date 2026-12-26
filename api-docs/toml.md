---
title: TOML documents
---
# TOML documents (development after Preview 20)

`System.Data.Toml` reads TOML 1.1 text into a read-only document. The root is
always a table, including for an empty document. A parse failure carries a message
and a zero-based UTF-8 byte offset. Parsing returns a document only after validating
all declarations.

```raven
let document = TomlDocument.Parse("[server]\nports = [8080, 8081]")!
let server = (TomlTable)document.Root["server"]
let ports = (TomlArray)server["ports"]
let first = (TomlScalar)ports[0]   // Kind is Integer, Text is "8080".
```

`TomlValue` is a sealed hierarchy. A match covering `TomlTable`, `TomlArray`
and `TomlScalar` is exhaustive.

`TomlTable` implements `Map<string, TomlValue>`. Keys use ordinal, case-sensitive
equality, and entries enumerate in source order. Use `Find` for optional lookup.
`TomlArray` implements `Sequence<TomlValue>` and supports zero-based indexing.
Inline tables and table headers produce the same table type. Consecutive array-of-table
headers append tables to an array.

`TomlScalar.Kind` distinguishes String, Integer, Float, Boolean, OffsetDateTime,
LocalDateTime, LocalDate and LocalTime. `Text` contains decoded string content,
decimal integers, floats without digit separators, lowercase booleans, or the
original date/time spelling. Temporal values retain their fractional precision
and offset. A local date or time acquires no implicit time zone.

The reader accepts signed 64-bit integers and limits recursive nesting of arrays
and inline tables to 128 levels. The first public API reads documents. It has no
writer, comment-preserving syntax tree or DTO mapper.

[Module reference](/docs/api/System/Data/Toml/) · [TOML 1.1 specification](https://toml.io/en/v1.1.0).
