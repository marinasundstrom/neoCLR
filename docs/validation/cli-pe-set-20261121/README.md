# Explicit PE-set loading — 2026-11-21

Baseline neoCLR 2d87f8d5b / Raven 54bc8948a. Adds public Rust host
`metadata_container::decode_modules` and routes interpreter mixed-input and native
root/module PE inputs through bounded declaration collection and full-catalog recheck.
No wire format, guest type semantics or compiler emission changes.

## Validation

- The real mixed-input loader executes `ValueForward.dll` with `ValueBoxes.dll` and
  a synthetic core. A neoIL caller constructs Payload(42), forwards it and reads 42.
  Consumer/provider order is reversed with identical results. Empty input succeeds;
  257 images, missing/duplicate providers and contradictory CLASS fail.
  `cargo test --test cli_nominal_extended imported_value_pe_set` — 1 passed.
- `cargo test --test cli_nominal_extended --test cli_extended --test cli_metadata`:
  54 + 6 + 13 = 73 passed, including existing Raven fixtures.
- `cargo test -p neoclr-codegen --test linking imported_value_cli_set_executes_natively`:
  1 passed. Native codegen reads the actual PE consumer/provider dependencies through
  the new batch loader, emits ARM64 code and the native caller observes 42.
- Native `imported_instance_calls_execute_natively`: 2 passed, covering existing C#
  and Raven consumers and explicitly bound String storage after the loading change.
- `python3 scripts/build-api-docs.py --check`: reference fingerprints pass. The new
  host API is in the existing manual runtime-hosting reference; it is not a RavenDoc
  guest type. No guest snapshot rebuild or website build is needed.

Captured logs are adjacent. Tests use the repository Xcode SDK environment. Existing
Raven binaries are reused; no claim of newly emitted Raven imported-value signatures.

## Remaining limits

Collection uses bounded progress passes, then reparses nominal inputs against the
complete catalog before lowering. It does not lower dependency bodies to answer type
queries. It returns Modules in input order, with normal linking/verification still
required. Current declaration cycles requiring unresolved value signatures fail;
legacy #Neo/NEOX/JSON/source providers do not supply CLI catalog declarations.
Imported primitive bindings beyond existing String support and value opcode operands
remain gaps. C# imported nominal signature emission and a Raven consumer are next.
The full class library and final format-default cleanup remain unqualified.
