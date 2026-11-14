# Enum-string converter qualification — 2026-11-14

Passed on macOS ARM64 with Raven `68481835e`, final local bundle
`target/json-enums-20261114/build7/bundle`. [Evidence](evidence.json) records source
and artifact hashes plus consumer output.

- 11 native JSON converter tests, including the nine foundation tests, enum names,
  aliases, flags, Unicode, numeric limits/policy, nested properties and attribute-only
  closed generic converter construction.
- Public sample, including explicit enum registration and its existing awaited
  MemoryStream round trip.
- Ten interpreter reflection-property tests, including exact nominal enum boxes and
  rejection of a boxed Int32 for an enum property.
- Two backend enum-query tests and six constructor-retention policy tests.
- Native API rendering and snapshot/source fingerprint checks. No website build or
  publication was performed.

Reproduce with a matching bundle/backend:

```sh
python3 scripts/validate-json-converters.py --bundle /absolute/path/to/bundle \
  --aot target/release/neoclr-codegen --output target/json-enum-validation
cargo test --test reflection_properties
cargo test --manifest-path runtime/codegen/Cargo.toml --lib enum_queries::tests
cargo test --manifest-path runtime/codegen/Cargo.toml --lib reflection_construction::tests
```

Earlier attempts found and repaired native enum-property admission, native enum-name
snapshots and closed generic attribute activation/retention discovery. A superseded
native run was stopped after a focused backend test exposed a vector-signature
mismatch; it is not passing evidence. Standalone interpreter invocation of the whole
converter suite still encounters its existing custom-attribute metadata binding
limitation; only the stated interpreter property tests are qualified here.

[Default-converter probes](../../experiments/json-default-converters/README.md)
record outstanding structural-union boxing and reflection-created enum-array gaps.
Nominal union defaults, numeric enum defaults, hierarchy mapping and Neo.Web response
format selection are not implemented or qualified by this slice.
