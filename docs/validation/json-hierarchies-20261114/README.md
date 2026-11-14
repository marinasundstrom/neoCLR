# Explicit JSON hierarchy qualification — 2026-11-14

Passed on macOS ARM64 with Raven `68481835e` and final local bundle
`target/json-hierarchies-20261114/build6/bundle`. [Evidence](evidence.json) records
source/artifact hashes and executable output.

- Fifteen native converter tests: the eleven previous contracts plus root/inherited
  mapping, nested properties/arrays, explicit closed families, self registration,
  malformed/unknown discriminators, invalid registrations and converter precedence.
  The existing converter-attribute test now uses an extensible converter class.
- Public async sample, including a declared Shape/Circle round trip and inherited Name.
- Existing JSON mapper corpus in native and interpreter execution.
- Ten focused backend snapshot/catalog/reachability tests.
- Native API rendering, public attribute constructor/property pages, and matching
  reference/source fingerprints. No website build or publication.

Reproduction with matching artifacts:

```sh
python3 scripts/validate-json-converters.py --bundle /absolute/path/to/bundle \
  --aot target/release/neoclr-codegen --output target/json-hierarchy-validation
python3 scripts/validate-native-json.py --packaged-tools \
  --bundle /absolute/path/to/bundle --case json --output target/json-mapper-regression
cargo test --manifest-path runtime/codegen/Cargo.toml --lib reflection_snapshots::
```

The initial combined native build reproduced a 10,970-instruction attribute-query
body exceeding the existing 8,192-instruction limit. Per-owner generated helpers
allow the same consumer to compile without changing that limit or retention policy.
Earlier source probes corrected propagation placement and Raven literal-dollar
escaping. Execution exposed the older IsOpen/generic-openness confusion and an
invalid test assumption that a Raven sealed-family root could be constructed;
final fixtures and admission use the actual neoCLR contracts.

This qualifies explicit class policies, not inferred closed-family membership,
union defaults, generic/interface hierarchies, nullable mapping or web negotiation.
The existing required-field and bounded-output behavior remains in force.
