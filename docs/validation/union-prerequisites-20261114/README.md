# Union converter prerequisites — 2026-11-14

Passed on macOS ARM64 using Raven `68481835e`. [Evidence](evidence.json) records
source and artifact hashes, consumer output, rejected inputs and focused-check logs.

- The compiled Raven sample passes in native and interpreter execution: generic
  structural Object transport, exact scalar values, reference identity, absence,
  nominal case names/order/types, public payload metadata and open case definitions
  discovered from a closed generic carrier.
- An unrelated Object fails with InvalidCast in both modes. The native failure uses
  the existing checked-cast path; it does not expose a generic UserFault.
- All 71 structural-composition tests, three nominal metadata tests, two focused
  backend tests, ten retention-selector tests and four API snapshot tests pass.
- Sixteen existing JSON converter tests and the async sample pass in both modes.
- The production native API reference renders the new type and member; the source
  fingerprint/reference check passes. No website build or publication was performed.

The final union qualification uses the pinned bundle runtime/backend and source-built
libraries. The JSON regression uses the same libraries and behaviorally unchanged
runtime, with the earlier backend preceding the final union-specific checked-failure
and declaration-retention guard corrections. Those corrections are exercised by the
final union sample; unaffected JSON evidence is reused. Final query-body changes
before the last rebuild were formatting-only. Build and report hashes distinguish
these checkpoints instead of claiming every command used the final binary.

System.Runtime and its dependent libraries were rebuilt together. The optional
PostgreSql library was then rebuilt against those artifacts solely to preserve the
existing complete API-reference inventory; no database execution is qualified here.
The historical CoreProbe DLL remains the documentation scaffold; its source
fingerprints accompany the matching production native reference.

Initial probes corrected source cast syntax, nested source-name retention, the
packaged retention helper, generic declaration-only retention, and native fault
classification. The final evidence supersedes those probes. Nominal discovery is
read-only: no case/attribute constructors run and no private carrier fields become
reflection or JSON contracts.

Reproduce with matching artifacts:

```sh
cargo test --test structural_compositions
cargo test --lib union_metadata
cargo test -p neoclr-codegen --lib union_objects
cargo test -p neoclr-codegen --lib generic_declaration_attributes
python3 -m unittest discover -s scripts -p test_project_retention.py
python3 scripts/validate-union-prerequisites.py --bundle /absolute/path/to/bundle \
  --aot /absolute/path/to/bundle/bin/neoclr-codegen --output target/union-validation
python3 scripts/build-api-docs.py --check
```

This is transport and declaration discovery, not automatic JSON conversion.
Native discovery from an open generic carrier definition, generic carrier-to-case
substitution, nominal active-case adapters and an Object-independent reflection-value
contract remain open. Structural Object adaptation does not imply Object inheritance.
