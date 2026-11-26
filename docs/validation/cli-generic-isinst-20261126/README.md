# Generic-parameter type tests — 2026-11-26

The extended writer persists isinst against type and method generic parameters as
standard VAR/MVAR TypeSpecs. The loader validates each parameter against the enclosing
owner/method scope and retains an Object stack result. Existing specialization decides
whether the concrete target is a value type (original box or null) or a reference
(target reference or null). No new opcode, feature bit, constraint or box allocation.
Generic castclass is not newly admitted; generic extraction uses existing unbox.any.

The authored fixture compares box identity and tests null/mismatch on both ordinary
CLR and extended images. CLR reflection also tests Object/reference identity. A
mutated out-of-scope MVAR is rejected by the runtime reader. Raven tests value and
reference targets through method parameter 0 and owner parameter 1, including
explicit extraction and reference identity.

The reduced Raven pattern `value is T` exposed a portable-planner gap in generic
pattern extraction, including compiler-introduced narrowed variables. The fix uses
existing unbox.any after a successful test for either value or reference substitutions,
retaining capability checks. Explicit discard already worked. The initial hypothesis
that a null designator needed admission was disproved by the unchanged sample failure;
that draft was removed. Focused tests cover implicit narrowing, explicit discard and
explicit binding, with ordinary CLR execution controls. Runtime Contract settings
are unchanged.
The focused test core additionally supplies the identity of NeoCLR.CoreProbe, which
owns nullable annotation markers but contributes no executable types to this sample.
This keeps the persisted dependency intact rather than dropping it from the artifact.

Validation commands (matching rebuilt Raven driver and metadata library):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-isinst tests/fixtures/cli-generic-isinst
dotnet matching/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll --object-library RavenObjectRoot2 -o tests/fixtures/cli-generic-isinst/RavenGenericIsinst.dll samples/metadata-forwarding/generic-isinst/Consumer.rvn
cargo test --test cli_nominal_extended cli_generic_isinst
cargo test -p neoclr-codegen --test linking cli_generic_isinst
python3 scripts/build-api-docs.py --check
```

Full-core emission passes generic isinst and reaches unsupported System.Void type-token
encoding. Full class-library execution/default-format qualification remain open.

Additional observed compiler gap: combining `Matches<Payload>(original) &&
Extract<Payload>(original) == original` in the sample was rejected as an unsupported
BoundBinaryExpression. This compound expression has not yet been isolated to its
operator/conversion cause; it remains follow-up compiler work, not a new language
restriction. The executable sample instead proves identity by mutating the extracted
reference and reading the original, using an already-qualified field path.

Compiler validation: the initial PortablePatternBodyTests baseline passed 12 tests.
The final focused suite passes 15 tests, including implicit narrowing, explicit discard
and explicit binding with real CLR value/reference/null/mismatch results. The final
run used `dotnet test test/Raven.CodeAnalysis.Tests/Raven.CodeAnalysis.Tests.csproj
--no-restore -p:BuildProjectReferences=false --filter FullyQualifiedName~PortablePatternBodyTests
/property:WarningLevel=0` after rebuilding Raven.CodeAnalysis for net11.0. The native
driver was separately built for net10.0 with NeoClrMetadataProject and
UseRavenCoreReference=false. Required whitespace formatting was run on the touched
compiler/test files. API source/reference fingerprints pass.

Final runtime results: two interpreter/metadata tests pass, including scope rejection;
one native test passes all ten authored/Raven entry points (three authored, seven
Raven). The authored CLR control and exact metadata snapshot pass. The matching
Raven compiler fix is commit b8a16222e. No guest API changes or unrelated website
build. A separate System.Void type-token slice and the recorded compound-expression
compiler case remain outstanding.
