# Generic initobj persistence — 2026-11-21

This bounded follow-up to generic declarations persists the runtime's existing default
initialization through standard CLI initobj (FE 15), with a TypeSpec containing VAR
(13 and compressed ordinal). It follows ECMA-335 II.23.2 and III initobj, using no new
#Nex record or runtime instruction. Object/ValueType ancestry and Raven semantics stay
unchanged. Reference instantiations default to null, value instantiations to their
existing runtime defaults; structural tuple defaults use the same runtime operation.

## Validation

- Authored generic class/struct Reset(T) overwrites non-default local storage and
  returns the default. The extended PE itself executes on .NET for Int32 and String.
  C# reader snapshot round-trips the exact bytes and standard VAR TypeSpec.
- Raven generic class/struct Reset methods compile from the retained sample with the
  current metadata DLL and Raven source 5cadb9164 (later main changes are docs only).
  Both engines invoke the actual extended images on closed Int32, structural-tuple
  and String owners through runtime-authored call sites: 12 cases per engine across
  authored/Raven images. These do not qualify Raven constructed-call-site persistence.
- Runtime admission rejects out-of-scope VAR, nil/non-type tokens and invalid local
  indices. A decoder unit test covers truncated and invalid token framing.
- 65 nominal loader tests and 203 C# metadata contract groups pass. The focused native
  test passes on macOS ARM64. Final focused checks cover added malformed operands.
  API reference fingerprints pass; no unrelated website build or full-core rerun.

The loader validates adjacent ldloca/initobj as a pair, preserving definite assignment
without exposing a fresh local to arbitrary pointer operations. It checks exact local
storage type, owner scope and maxstack, rejects branches into the second instruction,
and emits existing LocalAddress/InitializeObject runtime instructions. For already
initialized storage, standalone initobj still checks an exact typed managed pointer.
The C# declaration reader preserves IL bytes; executable instruction validation remains
runtime-owned, consistent with the existing metadata API.

## Reproduction

Use the repository SDK environments and fresh Raven output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-initialization fresh/authored
dotnet target/cli-generic-initialization-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenGenericInitialization.dll samples/metadata-forwarding/generic-initialization/Library.rvn
cargo test --test cli_nominal_extended
cargo test --lib initobj_requires_complete_non_nil_type_token
cargo test -p neoclr-codegen --test linking generic_initobj
python3 scripts/build-api-docs.py --check
```

The compiler snapshot uses the previous qualified compiler plus the rebuilt metadata
DLL. No Raven compiler source or Runtime Contract configuration changes are required.
Logs and fixture hashes are retained alongside this record.

## Remaining work

A fresh generic-field probe now progresses past local.initialize and fails at:
`extended CLI field operation requires a local instance field.` See field-probe.txt.
This is the constructed-owner member encoding gap, not a new Raven semantic restriction.
Direct nominal/primitive initobj operands, general uninitialized pointer provenance,
GENERICINST and constructed members, method generics, general open structural TypeSpecs
and memory views remain unported. The prior full-core ReadOnlySlice<T> gate is unchanged;
full class-library qualification and default-format cleanup are not claimed here.
