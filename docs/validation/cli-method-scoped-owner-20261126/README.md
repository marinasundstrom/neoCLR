# Method-scoped constructed owners — 2026-11-26

The full-core image failed at TypeSpec 164, signature 151183F4021E00118540: GENERICINST
with an MVAR argument. Both readers previously allowed method parameters in function
TypeSpecs but not constructed nominal TypeSpecs. They now admit MVAR in GENERICINST;
the host reader also preserves it while revalidating executable MemberRef owners.

Use-site scopes remain enforced by executable linking/verification. This is standard
CLI GENERICINST/MVAR persistence, not a new type-system rule, flag or instruction.
Open MemberRef signatures remain relative to the declaration's VAR parameters.

Validation:
- C# authoring, byte-preserving snapshot and CLR execution control return 42.
- Raven Roundtrip<T> constructs Box<T> and calls Read; Main returns 42 in interpreter
  and native execution. The authored fixture passes both engines too.
- A mutated constructed owner with MVAR 1 in an arity-one method is rejected before
  execution. The test permits rejection during decode, linking or verification;
  host metadata inspection alone is not the executable verifier.
- The project explicitly loads the native core's runtime-contract manifest, including
  Self. The direct CLI shorthand without that manifest failed to resolve imported
  Self and was not used as qualification. No compiler source changed.
- API fingerprints pass; no guest API signatures changed and no website build ran.

Reproduction with the matching local metadata API and repository SDK environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-method-scoped-owner /tmp/method-scoped-owner-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/method-scoped-owner/Consumer.rvnproj
cargo test --test cli_nominal_extended method_scoped_constructed_owner
cargo test --test cli_nominal_extended generic_method
cargo test -p neoclr-codegen --test linking cli_method_scoped_constructed_owner_executes_natively
python3 scripts/build-api-docs.py --check
```

Copy emitted images to tests/fixtures/cli-method-scoped-owner before Rust execution.
The Raven project uses the existing cli-typespec-20261114 reference bundle. Build its
net10 driver with the local NeoClrMetadataProject and UseRavenCoreReference=false.

Full-core retry uses the unchanged full-core.rvnproj source list from
 target/cli-method-bounds-20261121/full-core, copied to a fresh output directory.
It advances to `duplicate/self assembly reference`. Full class-library execution,
remaining persistence gaps and default-format qualification remain open. This slice
does not broaden every structural TypeSpec's generic scope; those paths still need
qualification as encountered.

All four existing generic-method interpreter tests also pass.
