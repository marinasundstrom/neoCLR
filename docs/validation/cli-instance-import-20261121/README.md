# Direct instance imports — 2026-11-21

Baseline neoCLR 200131e87 / Raven accc9783a. Compiler build 548420ba5 with matching
metadata DLL. No Raven compiler source or Runtime Contract settings changed.

## Evidence

- Focused C# nominal authoring passes, including HASTHIS (0x20) MemberRef signature
  checks and explicit-resolver instance-method resolution in the provider snapshot.
- 52 extended nominal runtime tests pass. C# and Raven consumers call Echo then
  Answer on a separately loaded String provider and return 42. Mutating Echo to static
  rejects the call contract in both provider fixtures. Existing static-import coverage passes.
- All 6 extended/global-import tests pass.
- Both provider/consumer pairs pass native macOS ARM64 execution.
- API reference fingerprint check passes. No website build.
- Reduced Choice advances from imported String.Replace ownership to unsupported
  System.Character isinst. Full-core TaskRunWork<T> generic admission is unchanged;
  earlier evidence is reused rather than claiming full-core compilation.

The Raven provider is the previously qualified source-owned String fixture. It was
built with CLI CoreProbe and explicit String ownership. Combining that provider with
the unrelated earlier native core correctly failed dependency selection; using the
matching CoreProbe alone selected its original String, so Echo was absent. Supplying
the existing ownership manifest selected the intended provider and compiled cleanly.
No dependency checks or source semantics were weakened. Runtime tests supply the
existing synthetic core; the fixture is not a complete source-core build.

Direct instance imports keep exact module/revision, owner, instance shape, parameters
and result checks. String uses its existing intrinsic receiver storage; no byref is
introduced. Native FunctionImport serialized fields are unchanged. Imported callvirt,
constructors (apart from existing core-base calls), value receivers, generic/interface/
nested owners, inherited lookup and general external nominal signatures remain gaps.
The String designation is neoCLR-specific UTF-8 storage, so no ordinary .NET execution
of this custom String provider is claimed.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/string-storage/ownership.json --reference tests/fixtures/cli-nominal-extended/RavenStringStorage.dll -o fresh/RavenInstanceConsumer.dll samples/metadata-forwarding/instance-import/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test --test cli_extended
cargo test -p neoclr-codegen --test linking imported_instance_calls_execute_natively
python3 scripts/build-api-docs.py --check
```

Create output parent directories and use repository SDK environment settings.
Hashes record exact compiler/provider/consumer artifacts. Final documentation,
variable-name and diagnostic edits are nonsemantic; the receiver-mismatch tests were
added before the final nominal suite run.
