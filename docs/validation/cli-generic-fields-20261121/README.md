# Constructed generic field metadata — 2026-11-21

Standard local GENERICINST signatures and TypeSpec-owned field MemberRefs now replace
the previous extended writer rejection for Raven generic field operations. No runtime
type-system change or #Nex record is introduced. This follows [ECMA-335](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf) II.22.25 and
II.23.2: member signatures retain the definition's formal VARs; actual owner arguments
are substituted at use. Category, arity, local definition, field identity/signature and
caller scope are checked. Field tokens cannot be used as methods.

## Validation

- Authored and Raven libraries include Identity<T> and Cell<T>, each with field Value,
  a value-taking constructor, Get, Replace and Clear. Probes.ReadClosed receives an
  Identity<int> and accesses its field through a concrete GENERICINST owner.
- Both engines execute 18 cases across the two retained images: class/struct field
  construction, replacement and subsequent reads for integer/tuple values; one concrete
  field-owner call; and class/struct clearing for both storage types per image.
  The authored Clear uses ldflda/initobj; Raven uses its existing default assignment.
- .NET loads the authored extended image and agrees on constructor/read/write/default
  behavior and the concrete field reader. The C# reader round-trips identical PE bytes and exposes open/concrete arguments through ReferencedGenericInstance.
- Malformed GENERICINST category/arity rejects in both readers. Out-of-scope owner VAR
  and a field MemberRef used by call reject in runtime admission. Authoring rejects
  initializing an addressed generic field with an incompatible Int32 target in both
  ordinary and extended CLI writers.
- 66 nominal metadata tests pass; the final focused interpreter/native tests are rerun
  with constructor and address coverage. The 203 C# metadata contract groups pass.
  API fingerprints are checked. No unrelated website build or full-core rerun.

The first native fixture attempt used raw reference allocation; the backend correctly
requires constructors. The retained fixtures now use actual authored/Raven constructors.
Address testing exposed an unnecessary metadata authoring restriction to local-only
initobj. The shared validator now permits exact managed references and tracks local/out
parameter initialization; runtime initialization semantics are unchanged.

## Reproduction and boundaries

Use the repository SDK environments and fresh Raven output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-fields fresh/authored
dotnet target/cli-generic-fields-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenGenericFields.dll samples/metadata-forwarding/generic-fields/Library.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking generic_field_members
python3 scripts/build-api-docs.py --check
```

Compiler source is Raven 5cadb9164; subsequent main commits only change documentation.
The compiler snapshot uses the updated metadata DLL. Runtime Contract configuration,
Raven semantics and ordinary target ownership remain unchanged. Host-generated calls
select closed owners and invoke actual extended dependencies; this is not qualification
of Raven-generated constructed method call sites. The latter still need TypeSpec-owned
method MemberRefs. The fresh call probe reaches `extended CLI instruction outside
profile: new.constructed` (source and log retained). Imported generic owners/fields,
nested constructed field storage, method generics, constraints, inheritance/interfaces and memory views
remain open. Existing 263-source ReadOnlySlice<T> full-core evidence is unaffected;
this is not full-core completion or a default-format change.
