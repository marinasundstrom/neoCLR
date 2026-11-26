# Nested imported types — 2026-11-26

Extended output now writes nested TypeRefs with a declaring TypeRef ResolutionScope,
rooted in an AssemblyRef. Nested namespaces remain empty; each declaration retains
its own arity. Constructed uses remain ordinary GENERICINST TypeSpecs. The C# reader
validates scope chains and retains the existing TypeReference resolution view and
exact snapshot. The Rust reader separates full CLI names (Outer+Inner) from runtime
names and resolves dependency declarations by full name, including enclosing arity.
See the existing [extended profile](../../design/extended-cli-v1.md) and
[nested generic contract](../cli-nested-generics-20261121/README.md).

Static method imports now retain their nested declaring reference, as instance and
generic member imports already do. Field import and explicit field-contract APIs
admit nested owners under their existing storage/access restrictions. The writer uses
the declaring chain for member ownership rather than inventing top-level leaf types.
No new serialized extension, Raven compiler source or Runtime Contract setting changes.

## Execution and validation

The provider has Envelope and Envelope<T>, each with Item<T> and Plain nested types.
Six authored entries exercise construction, instance calls, static nested calls and
field reads, preserving distinct identical leaf names under both outer declarations.
Three Raven entries exercise the nongeneric outer's generic item and plain static
member. All nine return 42 in both engines. Host assertions check four nested TypeRef
scopes with empty namespaces and byte-exact snapshots. Both readers reject cyclic and
missing declaring scopes. The six interpreter nested tests include existing local,
generic-value and malformed ownership regressions.

The sample is `samples/metadata-forwarding/imported-nested/Consumer.rvn`.
The two malformed DLL fixtures are intentional negative inputs.

## Native lexical-owner correction

Execution exposed an existing native specialization gap: Plain nested inside
Envelope<T> does not capture T, but the backend required redeclaring enclosing
parameters. This was reproducible without imports or CLI persistence. Source and
interpreter semantics already permit the declaration; no implicit parameter capture
is added by this fix.

The private compiler projection now distinguishes closed executable shapes from
lexical-only companions. The latter retain ownership/access context without closing
fields, running an initializer or granting a closed reflection construction view.
Captured owners continue to specialize normally. Renamed nongeneric owners and
appended lexical rows retain correct name/row mappings; companions are marked in the
private report and excluded from closed reflection catalogues and executable
interface-conformance discovery. Source artifact metadata remains unchanged.

A nonserialized source-declaration access proof preserves existing private lexical
rights across specialized shapes. Unrelated code remains rejected. It is not a
runtime type-identity equivalence and does not change readonly constructor authority.
The trusted row-preserving compiler rewrite restores this proof alongside existing
interface proofs; deserialization cannot supply it.

Focused native unit regressions cover a generic enclosing type with an unused T field
and a failing initializer that must not run, private access to a closed enclosing
instance, unrelated-access rejection, and existing captured-owner specialization.
The serialization regression checks omission, forged-input rejection and trusted
restoration. The field-access/accessibility suites retain their existing behavior.

## Full-library retry

Unchanged source projects and the same qualified production core retain previous
Runtime Contract and target settings. Saved projects, commands and statuses are in
`foundation/`. These are emission checkpoints, not full-library execution claims.

| Library | Result |
| --- | --- |
| Neo.Configuration.Abstractions | Now emits successfully |
| Neo.Options.Abstractions | Still emits successfully |
| Neo.Localization.Abstractions | Advances to indexer parameter-attribute restriction |
| Neo.DependencyInjection.Abstractions | RuntimeTypeHandle attached-primitive declaration gate remains |
| Neo.Logging.Abstractions | Generic virtual-call persistence remains |

Compiler Count/Dispose integration ownership, dependent-library execution and default
extended-format gates remain open. This slice does not qualify every imported nested
signature/storage combination or finish the migration.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in Raven's driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-nested fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/NestedProvider.dll -o fresh/RavenNestedConsumer.dll samples/metadata-forwarding/imported-nested/Consumer.rvn
cargo test --test cli_nominal_extended nested
cargo test -p neoclr-codegen --test linking imported_nested_types
cargo test -p neoclr-codegen --lib nested_
cargo test --features native-metadata --lib native_declaration_access_proof
cargo test --test field_access --test accessibility
python3 scripts/build-api-docs.py --check
```

Copy fresh fixtures before engine tests. Rust checks use CARGO_INCREMENTAL=0.
Host API reference entries are updated; no unrelated website build is required.
