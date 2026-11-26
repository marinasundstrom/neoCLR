# Production nullable marker — 2026-11-26

Added System.Runtime.CompilerServices.NullableAttribute from the .NET constructor/
field/usage contract. Raven classes are sealed by default; using the explicit sealed
keyword initially produced a closed-hierarchy diagnostic and was corrected before
validation. No compiler change or language semantics change was needed.

The sample now links the production Attribute, AttributeUsageAttribute, AttributeTargets,
ParamArrayAttribute and NullableAttribute declarations. Its Byte/FlagsAttribute foundations
remain bounded fixtures. The real marker's scalar constructor stores its flag; its vector
constructor retains a caller array, proven by mutating the caller array and reading the
field. The fixture lacks the nominal Array view for .Length, so it checks element values
and aliasing; exact constructor signatures/field type are also checked by reference tooling.
Existing null/success/mismatch cases remain. All eight authored/Raven outcomes pass in
each engine (six returns of 42, two expected InvalidCast failures).

Production attributes exposed an explicit-scope self reference for System.FlagsAttribute.
The writer now resolves attributes explicitly scoped to its own exact identity to local
constructors. The sample exercises usage enums and named Inherited=false metadata.
The full-core retry advances beyond that path, but another duplicate/self AssemblyRef
remains. Its source is not yet traced. Full class-library/default-format qualification
is incomplete.

Reproduction with repository SDK environment and Raven main 80e347511, matching metadata DLL/PDB:

```sh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/owned-strings/OwnedStrings.rvnproj
cargo test --test cli_nominal_extended owned_string_casts
cargo test -p neoclr-codegen --test linking cli_owned_string_casts_execute_natively
dotnet docs/experiments/raven-target/bin/Debug/net11.0/Probe.dll --nullable-marker-reference /tmp/nullable-marker-base.dll /tmp/nullable-marker-reference.dll
python3 scripts/build-api-docs.py --refresh /tmp/nullable-marker-reference.dll --check
```

Copy the freshly emitted RavenOwnedStrings.dll to tests/fixtures/cli-owned-strings before
Rust checks. The authored fixture is unchanged. Full-core uses the existing project
at target/cli-method-bounds-20261121/full-core/full-core.rvnproj, whose source globs include
the new marker. Earlier terminal attempts were not used as final evidence.

The documentation reference projection validates its existing embedded marker's two
constructor signatures, readonly byte[] field and usage targets/inheritance, then promotes
visibility to match the production source. Input is the baseline checked-in reference,
not an independently rebuilt whole core. Native rendered archive coverage is explicitly
manual; no website build/publication or complete reference regeneration is claimed.
.NET reference: https://github.com/dotnet/runtime/blob/main/src/libraries/System.Private.CoreLib/src/System/Runtime/CompilerServices/NullableAttribute.cs
