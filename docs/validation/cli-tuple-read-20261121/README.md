# Structural tuple field reads — 2026-11-21

LoadTupleElement persists as standard ldfld (0x7b), a MemberRef field signature,
and a structural tuple TypeSpec owner. ItemN is positional and one-based; the
authoring API remains zero-based. Names in tuple signatures remain descriptive.
No changes to Raven's language behavior, Runtime Contract selection or tuple
runtime storage. Both metadata readers check member position and field signature.
The Rust loader maps the read to the existing Field operation and adapts scalar
storage to the CLI evaluation stack.

Validation:
- dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
  --extended-tuple-read target/cli-tuple-read-20261121/authored:
  authoring, snapshot roundtrip and invalid-position rejection.
- Raven neoclr --extended-cli --library --core-reference
  api-docs/reference/NeoCLR.CoreProbe.dll compiles
  samples/metadata-forwarding/tuple-reads/Consumer.rvn.
- cargo test --test cli_nominal_extended cli_tuple_: two tests pass. Authored
  Main and Raven Example.Main return 42; injected native-IR callers construct (7,42)
  and call each persisted Read method to verify nonzero second-element selection.
  Malformed Item3 for a two-element tuple is rejected.
- cargo test -p neoclr-codegen --test linking cli_tuple_reads: authored Main and
  Raven Example.Main each return 42 in native execution on macOS arm64.
- python3 scripts/build-api-docs.py --check: matched fingerprints pass.

The distinct-element callers use existing runtime tuple construction, not extended
CLI tuple construction. Direct host Value::Object tuple inputs are not admitted by
the current host boundary; that is unchanged. Native checks use default tuple values.
Tuple updates, construction and field addresses are not qualified by this slice.

The compiler uses the rebuilt metadata DLL. Full source-core project at
target/cli-tuple-read-20261121/full-core/full-core.rvnproj advances from tuple.load
to TypeReflectionExtensions.CreateInstance's parameter array marker. Full native
class-library execution and the default-format switch remain unqualified. The
extension reuses standard field framing but unmodified CLR cannot understand the
structural tuple TypeSpec. Public guest signatures and native rendered API archive
are unchanged; the host manual documents the additional persistence support.
