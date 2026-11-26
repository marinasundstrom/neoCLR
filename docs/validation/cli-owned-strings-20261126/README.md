# Source-owned String cast operands — 2026-11-26

String castclass/isinst operands select the owned TypeDef when the complete core
identity equals the output identity. External cores retain TypeRefs. This reuses
the owned nominal token helper introduced for ancestry; the runtime readers and
String semantics need no changes. The authored image has no AssemblyRefs and retains
its exact read/write snapshot. Missing-base regression checks still pass after the
helper's diagnostic was generalized to "missing owned core type".

RootValue exercises successful String testing/casting; Null exercises a null cast;
NoMatch returns 42 after a failed type test; Mismatch must terminate with InvalidCast.
The authored and Raven fixtures share these outcomes. The runtime host explicitly
selects each image's Object root. The Raven sample uses the adjacent bounded source
core and its primitive/unit runtime-contract manifest, not the full class library.

The Raven sample exposed a general parser defect: an expression-bodied `value is
string` consumed the next declaration's public modifier as a capture. Metadata
inspection confirmed RootValue was internal (0x93) while the other functions were
public (0x96). The focused fix and three tests were already on the porting branch
in 5f65533a5f332c4fcab3253d25d8e57fbf5c0042 and were reused on main without merging the
branch. All three tests fail before the fix; all 41 PatternSyntaxParserTests pass
after it. The original expression-bodied sample is retained to exercise the fix.

Reproduction with the matching metadata/compiler build and repository SDK environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-owned-strings /tmp/owned-strings-output
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-owned-bases /tmp/owned-base-regression
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/owned-strings/OwnedStrings.rvnproj
cargo test --test cli_nominal_extended owned_string_casts
cargo test -p neoclr-codegen --test linking cli_owned_string_casts_execute_natively
python3 scripts/build-api-docs.py --check
```

Copy the emitted images into tests/fixtures/cli-owned-strings before Rust tests.
Build Raven's net10 driver against the local NeoClrMetadataProject with
UseRavenCoreReference=false. Compiler regression tests use the net11 source build
and the PatternSyntaxParserTests filter, with BuildProjectReferences=false.
API fingerprints pass; no guest public API changes or website build.

Open gaps observed during this slice:
- Nullable-annotated source-core Cast(object?) -> string? triggers a self AssemblyRef
  rejection. Inspection identifies the writer's NullableAttribute emission using
  CoreScope(CoreLibrary); marker persistence remains to be implemented.
- Passing null! directly to the nonnullable object parameter produced RAV1503/RAV1509;
  retain this as a compiler conversion follow-up, checking the porting branch first.
  The final fixture uses a default-valued object local so runtime null behavior is
  still tested. Neither observation defines new nullability semantics.
- Full-core emission advances from owned String to another owned Object reference
  request with the parser correction included. Full-core/class-library
  execution and the default-format switch remain incomplete.

The full-core source list is unchanged from
target/cli-method-bounds-20261121/full-core/full-core.rvnproj, copied to a fresh directory.

Required whitespace formatting completed for both touched Raven projects; one reported
workspace-load warnings with successful completion.

Final results: all eight authored/Raven outcomes pass in each execution engine
(six returns of 42, two expected InvalidCast terminations).
