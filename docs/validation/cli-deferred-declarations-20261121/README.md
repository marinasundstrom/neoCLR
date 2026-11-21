# Deferred nominal declarations — 2026-11-21

Baseline neoCLR 84a5ac995 / Raven 435d97e59. Internal Rust loader refactor only:
no compiler, wire format, public API or source-language change. Existing fixture
artifacts are reused; no unaffected compiler rebuild or public API snapshot refresh.

## Validation

- One internal phase-boundary test passes. It inspects nominal declarations with a
  corrupted method opcode, then confirms both explicit lowering and public decode
  reject that executable body. Valid metadata is available before instruction decoding.
- 6 extended/global-import, 13 CLI metadata and 53 nominal runtime tests pass (72).
  These replay existing Raven consumers, including recent imported-instance and value
  boxing fixtures, with normal explicit synthetic core selection.
- Native macOS ARM64 executes the existing C# and Raven class/struct fixtures through
  the shared nominal decoder, covering 12 entry methods per image plus tuple callers.
- Diff checks pass. Website/API public claims are unchanged; no site build is needed.

The prepared nominal stage owns its collected metadata and references its original
PE image and four heap slices. Body bytes are not copied. Only consuming lower returns
an executable Module; it takes no replacement image argument. Entry-point signature
validation now belongs to collection, so the first diagnostic for an image with both
bad entry metadata and bad code may change. Supported executable behavior is unchanged.

The scalar-only CLI path retains eager lowering. No dependency catalog/resolver,
imported-value admission, cycle policy or source-core completion is claimed here.
The existing imported Character and generic full-core gaps remain. This is the first
implementation boundary of the imported-value loading plan.

```sh
cargo test --lib declaration_stage_tests
cargo test --test cli_extended --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
```

Use repository Xcode SDK environment settings. Hashes identify the primary reused
fixtures. [Plan and implemented boundary](../../design/extended-cli-imported-values.md).
