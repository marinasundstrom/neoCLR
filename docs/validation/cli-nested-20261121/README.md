# Nested declaration persistence — 2026-11-21

Standard CLI NestedClass rows now preserve nongeneric nested class/struct ownership.
This is a prerequisite for Raven nominal union carriers, not complete union support.

## Validation

- 203/203 C# metadata contract groups pass. Focused authoring compares ordinary and
  extended images on .NET, retaining two identically named Cell types under separate
  owners, constructors/fields and a result of 42. Facade ownership survives readback.
- 13 CLI loader and 39 extended nominal tests pass (52 total), including malformed
  owner indices, duplicate ownership and cycles. Runtime declaring IDs, CLI origin
  names and owner tokens are retained.
- The fresh Raven NestedTypes sample compiles without diagnostics and returns 42 in
  both interpreter and native macOS ARM64 execution. The C# image also runs in both.
- API reference/source fingerprint check passes; no unrelated website build.
- Actual 263-source System.Runtime retry still fails NEOMETA003 nominal declaration
  admission, reporting System.UriError. The reduced Choice union also still rejects.
  Do not infer complete union support, full-core compilation or default-format readiness.

## Bounds and findings

Nested declarations use their outer logical module. An initial runtime manifest check
incorrectly required an owner-qualified namespace module; that was fixed. Runtime
names retain dotted lexical qualification required by existing validation; CLI origins
retain Outer+Inner and enclosing tokens. Colliding dotted names reject rather than
alias identities. Nested interfaces/enums, generics and imported nested references
remain outside this bounded profile. Public/internal nesting and a 16-level bound
match existing authoring contracts. Invalid nested relationships reject before execution.

Auditing the native Choice carrier showed nested value case types, value-type virtual
methods and generated discriminator/payload storage. Nested ownership alone does not
admit that carrier; remaining declaration/body prerequisites must be addressed in later
slices without redesigning Raven semantics. The full-core error differs from the prior
Character slice's EncodingError report; this evidence makes no claim that full
EncodingError bodies or its dependencies are qualified.

## Reproduction and provenance

Base neoCLR 7747a34b2 and Raven 548420ba5 on main. The copied Raven compiler was rebuilt
from that Raven source in the preceding slice; this run replaces its metadata DLL with
the current matching project build. No Raven compiler source or Runtime Contract change.
Saved artifact and compiler hashes are in SHA256SUMS. Runtime tests supply the existing
synthetic core; Raven compilation uses the earlier native core reference. That fixture
is not complete source-core qualification.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenNestedTypes.dll samples/metadata-forwarding/NestedTypes.rvn
cargo test --test cli_nominal_extended --test cli_metadata
cargo test -p neoclr-codegen --test linking extended_cli_nested_types_execute_natively
python3 scripts/build-api-docs.py --check
dotnet matching-compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use repository .NET/Xcode SDK environment settings and fresh output directories.
The final XML remark change is documentation-only. [Encoding and primary-source
comparison](../../design/extended-cli-v1.md#nested-declarations--2026-11-21).
