# Serialized type-name syntax foundation — 2026-11-27

This internal codec is a prerequisite for the type-valued attribute migration, not
completed attribute loading. It parses and re-encodes the bounded nominal/generic/vector
name syntax while retaining assembly scope text separately for each generic argument.
No assembly loading, type resolution, attribute construction or public API is introduced.
The extended attribute reader/writer still reject type-valued payloads.

## Comparison and validation

The .NET 10 probe uses
[System.Reflection.Metadata.TypeName](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.typename?view=net-10.0)
to project twelve cases into escaped nominal definition names, generic arguments,
vector depth and assembly scope. Rust matches those projections and round-trips each
parsed value through its canonical bracketed form. Cases cover local names, optional
leading spaces, complete assembly identities, nested generic definitions, qualified and
unqualified generic arguments, jagged vectors, escaped delimiters (including a literal
plus beside a nesting separator), open definition names and Unicode.

Names remain escaped so a literal plus cannot become a nesting delimiter. Assembly
text remains an unresolved scope, not a host-reflection identity. Arity/member existence,
assembly identity validation and forwarding belong to the later catalog-resolution
step; this parser does not assert that syntactically admitted names denote real types.

Focused negative tests reject malformed delimiters/escapes, nil names/scopes, trailing
data and control characters. Input is bounded to65536 UTF-8 bytes,256 shape nodes and
16 levels (the boundary is rejected). Vectors count toward the node budget. Pointer,
byref and multidimensional array syntax, special assembly-name escaping and structural
shape names remain outside this initial codec. These are admission gaps, not changed
runtime semantics or a decision to retire existing types.

## Reproduction

With repository SDK environments and CARGO_INCREMENTAL=0:

```sh
dotnet run --project docs/validation/cli-type-name-codec-20261127/probe/Probe.csproj > target/cli-type-names.json
cmp target/cli-type-names.json tests/fixtures/cli-type-names/dotnet.json
cargo test --lib cli_metadata::type_names
```

Two focused tests pass: .NET fixture projection/roundtrip and malformed/bounded-input
checks. The probe is a metadata-syntax oracle, not a Raven or guest-execution consumer.
No interpreter/native behavior, Runtime Contract, compiler code or format default
changes; engine qualification is required when the codec is connected to attribute
payloads. No public API documentation snapshot or website build is needed here.

## Next step

Connect C# attribute payload writing/inspection and Rust attribute constructor/data
reading to signature-preserving name conversion and explicit catalog resolution.
Qualify nominal/local/imported, generic, nested and vector type constants with Raven
execution in both engines. Structural tuple/function/union/intersection constants still
need the necessary extended mapping identified in the preceding type-attribute audit.
Full-library compilation, output-default simplification and final integration handoff
remain open.
