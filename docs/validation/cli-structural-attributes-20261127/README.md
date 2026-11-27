# Structural type-valued attributes — 2026-11-27

Existing CustomAttributeTypeValue signatures now persist through a required feature
and inline TypeSpec token, preserving native structural identities. See the format
assignment and ECMA comparison in [extended CLI v1](../../design/extended-cli-v1.md#structural-type-valued-attribute-constants-2026-11-27).

## Validation

- `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
  --extended-structural-attributes OUTPUT`: C# tuple/vector/union/intersection/function
  shapes, tuple names, original payload and byte-identical snapshot pass. Attribute
  constructors contain terminal failure and are never executed by inspection.
- C# and Rust reject missing required feature, non-TypeSpec token, nonstructural
  TypeSpec target and open generic structural constant. The latter points to a valid
  callable TypeSpec containing MVAR, valid for its generic function but not a constant.
- `cargo test --lib cli_metadata::attributes`: four existing parser tests pass.
- `cargo test --test cli_nominal_extended structural_attribute_constants`: one pass;
  inspects represented shapes and executes Main42. After adding open/nonstructural
  controls, `cargo test --test cli_nominal_extended attribute` passes 18 of 19 including
  this test. The old invalid_type_attribute_owners_reject_before_execution expectation
  rejects owner 0x21 (Field row 1), which prior field-attribute support now admits. That
  expectation is scheduled for a separate fix; it is unrelated to tagged payloads.
- `cargo test -p neoclr-codegen --test linking structural_attribute_constants`: one
  native execution pass, Main42.
- Raven main compiles `samples/metadata-forwarding/structural-attributes/Consumer.rvn`
  with the rebuilt metadata bridge. The sample compares reflected tuple and function
  constants to typeof identities. Full-core interpreter returns Int32(42), exit42;
  native exits42 with existing DAM2004 warning and explicit roots from
  `samples/metadata-forwarding/type-values/reflection-roots.json`.
- `python3 scripts/build-api-docs.py --check` passes. No website build required.

The saved project uses NeoClrRoot for the repository path; tested target projects
used absolute paths. Runtime invocation/SDK environment matches the preceding
[type-value slice](../cli-type-values-20261127/README.md), substituting this target
folder for the consumer. Rust uses CARGO_INCREMENTAL=0. Hashes identify fixture,
Raven consumer and full-core inputs. The Rust fixture covers union/intersection data;
Raven runtime inspection specifically covers tuple/function values.

No compiler source, Runtime Contract, constructor execution, nominal class carrier,
format-default or language-semantic changes. Stock CLR cannot interpret structural
payloads; old extended readers reject the required feature. Named type constants,
attribute-value arrays and broader unsupported payload kinds remain gaps. Full-library
compilation, format default simplification and integration handoff remain incomplete.

## Follow-up owner-test correction

The stale expectation was confirmed: only Field row 1 among the old malformed-target
list is admitted. The updated test checks retained Field token 0x04000001 and payload,
while keeping all genuinely invalid owner cases. This is an expectation correction,
not a runtime relaxation. All 19 attribute tests pass after this correction.
