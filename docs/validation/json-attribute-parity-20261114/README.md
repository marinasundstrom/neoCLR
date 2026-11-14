# Interpreter JSON converter parity — 2026-11-14

Passed on macOS ARM64 with Raven `68481835e`. [Evidence](evidence.json) records
source/artifact hashes, executable results and focused-check logs.

- Sixteen converter tests pass in both native and interpreter execution, including
  typeof converter attributes, closed generic converters and explicit hierarchy policies.
- The public async sample passes in both modes, retaining its internal enum.
- Fourteen focused runtime reflection tests pass, including scoped type snapshots,
  closed generic identity, allocation limits and rejected enum/service contracts.
- API reference source fingerprints and snapshot checks pass.

The final bundle reuses the preceding numeric-enum bundle's compiler, class libraries
and native backend. Only the interpreter runtime is replaced and its manifest hash
updated. Runtime Contract configuration, compiler encoding, public signatures and
class-library binaries are unchanged. No website build or publication was performed.

The earlier full-suite interpreter failure is resolved by materializing fixed
TypeInfo attribute values through the scoped Object foundation. The first combined
run then exposed an internal-enum construction access mismatch in the async sample.
The final runtime uses the existing checked EnumBox operation for reconstruction;
ordinary constructor access checks remain unchanged. The final combined report
supersedes that initial failed run, whose digest is retained as investigation evidence.

Reproduction with matching artifacts:

```sh
cargo test --lib reflection_
python3 scripts/validate-json-converters.py --bundle /absolute/path/to/bundle \
  --aot /absolute/path/to/bundle/bin/neoclr-codegen --interpreter \
  --output target/json-parity-validation
python3 scripts/build-api-docs.py --check
```

This is bounded interpreter qualification, not complete reflection/JSON parity.
Int32-only enum support, named type-valued attribute producer gaps, generic attribute
syntax, structural/nominal union prerequisites and Neo.Web negotiation remain open.
