# Type-valued attribute migration audit — 2026-11-27

This is an audit and next-slice design input, not implemented extended payload support.
All recent attribute-owner slices are committed; payload coverage remains separate.
The public probe creates a TypeInfo-parameter attribute whose constructor terminally
fails if invoked, then inspects native output without invoking it. It checks nominal,
vector, constructed-generic, structural tuple and function signatures. All five retain
their shape/identity in native snapshots and reject in the extended writer. See
[results.json](results.json) and [probe](probe/Program.cs). The existing `--type-attributes`
metadata test also passes. The constructed type's metadata name is Box`1, not Box;
the initial probe expectation was corrected, with no runtime change.

## Existing implementation boundaries

- `CustomAttributeTypeValue` already stores a SignatureType. Native writer emits that
  signature directly and native reader reconstructs it. Keep this public contract.
- `CustomAttributeDefinition.GetValue` rejects type-valued CLI projection explicitly.
- Extended writer admits only supported primitives and Int32 enums as fixed arguments;
  C# reader has the same restriction. Rust `cli_metadata/attributes.rs` recognizes
  primitive and enum constructor signatures/payloads, not descriptor-valued arguments.
- The previously migrated owner tables do not solve this payload gap. Type-valued
  converter/closed-hierarchy annotations remain unqualified in extended output.
- Attribute arrays remain unsupported in the existing native public contract too;
  do not conflate an array *type constant* with an array *attribute argument*.

## CLI comparison and observed control

[ECMA-335 sixth edition, II.23.3](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf)
encodes System.Type fixed arguments as SerString type names, optionally assembly-qualified.
That is distinct from a TypeSpec token in the attribute blob. The compiled CLR control
uses an unqualified local name and an assembly-qualified Int32[] name. Its blob names
System.Runtime, while reflection resolves the array element to System.Private.CoreLib.
Therefore a codec must preserve source assembly scope and resolve through the explicit
catalog; display names and host reflection identities are unsuitable persistence inputs.
The neoCLR TypeInfo descriptor is an existing platform distinction, not a reason to
encode ordinary nominal types differently.

## Next implementation and remaining design

Implement a shared, bounded type-name codec for nominal identities and CLI-representable
compositions first: preserve assembly identity, nesting, generic arity/arguments and
vector shape; use existing signature objects at the API boundary. Pair C# authoring and
inspection with Rust constructor/payload decoding and catalog resolution. Preserve the
selected core and reject ambiguous, missing or malformed identities. Keep custom
attributes data-only; parsing must not construct attributes or load arbitrary host types.
Qualify local/imported nominal and constructed/vector constants with CLR controls,
negative cases, and a Raven consumer in both engines before calling that slice complete.

Structural tuples, unions/intersections and function types must retain their existing
runtime shapes; substituting ValueTuple, Object or an invented nominal carrier would
change semantics. Standard CLI type-name syntax does not directly identify these
neoCLR shapes. Compare a required #Nex binding from attribute row/argument ordinal to
an existing TypeSpec against a versioned structural name grammar. A token binding can
reuse signature validation and identity but adds cross-table ownership validation; a
name grammar avoids a companion table but duplicates the structural type grammar and
escaping/resolution rules. No tag, placeholder blob value or new grammar is assigned by
this audit. Any extension must be required/validated and must not silently reinterpret
ordinary CLI payloads. Structural support remains part of the migration goal.

## Reproduction and limits

With the repository .NET SDK environment:

```sh
dotnet run --project docs/validation/cli-type-attribute-audit-20261127/probe/Probe.csproj
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --type-attributes
```

This probe validates metadata persistence/inspection, not guest execution or Raven
compiler support. No compiler source, Runtime Contract, runtime implementation, public
API or format-default change. The full-library compilation and final format-selection
cleanup gates remain open; compiler discrepancies retain the agreed integration owner.
