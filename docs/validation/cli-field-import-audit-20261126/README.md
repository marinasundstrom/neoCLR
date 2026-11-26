# Imported field persistence audit — 2026-11-26

Historical checkpoint: reference-class field loads/stores are now implemented in
[the following slice](../cli-imported-fields-20261126/README.md). The retained probe
and rejection describe the audited revision below, not current behavior.

Audited neoCLR main at fd1cb8125. This is a confirmed migration gap, not new
admission or an executable-consumer qualification. No Raven source changes.

The retained C# probe creates and round-trips an extended provider with a public
Int32 field on a nongeneric class. ImportReference succeeds in a separate consumer;
LoadField validates, but WriteExtendedCliAssembly rejects `field.import.load`.
The recorded diagnostic comes from running this probe against the current project.

Reproduce by compiling Program.cs in a net10.0 console project with implicit usings
and a project reference to tools/metadata/NeoCLR.Metadata.Experimental. The probe
expects the current rejection; remove that expectation when implementing support.
It is evidence for this audit, not a permanent regression test requiring rejection.

## Layers to port together

- Model/ImportedFieldReference.cs: nongeneric reference-class imports are admitted;
  generic/value owners still require IsNative snapshots. Extended snapshots need
  appropriate admission with preserved access/category/signature validation.
- Model/ExtendedCliWriter.cs: FieldToken handles local definitions/constructions;
  body emission lacks field.import.load/store. Use ordinary FIELD MemberRefs with
  TypeRef or constructed TypeSpec owners, retaining exact dependency identities.
- Model/ExtendedCliReader.cs and src/cli_metadata/nominal.rs: validate imported
  field references against the resolved owner, signature, visibility and storage
  category. The Rust TypeSpec field path currently accepts tuples or local
  Type::Constructed owners, not imported Type::Scoped owners.
- Runtime resolution must obtain layout from the resolved provider, not assume a
  MemberRef RID is a field ordinal. Preserve inherited offsets and static/instance
  distinctions, readonly rules and existing value-receiver restrictions.

Next qualification needs authored positive/negative references plus a separately
compiled Raven provider/consumer in both engines. Existing native field-import
semantics are the authority; this audit does not authorize changing them.

This is distinct from fields *storing* imported types, already qualified in
[the storage slice](../cli-imported-storage-20261126/README.md). The full dependent
library gate also retains the separate Count finality compiler discrepancy; fixing
this field gap alone will not close that gate.
