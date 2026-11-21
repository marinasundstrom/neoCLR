# Internal dependency declaration catalog — 2026-11-21

This prerequisite implements exact assembly-scoped declaration lookup before body
lowering. It does not enable imported value signatures or change Raven emission.

Validation: `cargo test --lib declaration_stage_tests` — 2 passed, 0 failed.
[Captured output](tests.log). Fixtures include C# and Raven String providers,
a String consumer, a grapheme provider and an ordinary value provider. Tests verify
exact identity/version selection, duplicate and missing provider rejection, invalid
TypeRef tokens, the provider-count bound, nominal value classification distinct from
primitive storage, and successful later lowering of every collected image.

No compiler rebuild or engine execution was needed: production decode and execution
paths do not yet consume the catalog. The unchanged paths retain the
[previous slice's engine evidence](../cli-deferred-declarations-20261121/README.md).
This does not establish imported-value execution or full class-library compilation.
