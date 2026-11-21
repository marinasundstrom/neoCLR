# Ref/out persistence — 2026-11-21

This slice preserves existing managed-reference method contracts using standard CLI
BYREF signatures and Param.Out. The C# API and Rust reader preserve output positions;
MemberRef signatures retain byrefs and resolve output modes from the declaration.
Scalar and scoped generic ldobj/stobj operands now use TypeSpec tokens. The loader
tracks stack types, leaving assignment/provenance to the existing runtime verifier
and engines. Ordinary native ref parameters use the existing address representation.

Raven's imported module-function emitter and CreateFunctionReference previously
rejected ref/out even though imported nominal methods admitted them. Both now
preserve the existing contract. Runtime Contract settings and .NET emission are
unchanged. No callback byrefs, readonly/in, reference escaping or nullable redesign.
The interpreter checks callee output assignment dynamically; native emission proves
whole-slot assignment. Param.Out is not itself a CLR runtime assignment guarantee.

## Reproduction and evidence

Use the matching metadata project and rebuilt Raven driver. Commands need the local
.NET SDK and Xcode SDK settings recorded in earlier validation notes.

```
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-out fresh/authored
dotnet run --project ../Raven/tools/NeoClrMetadataProbe -p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -- --out-import-driver /Users/robert/Projects/Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll /Users/robert/Projects/neoclr fresh/raven
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking out_parameters
cargo test -p neoclr-codegen --test values ordinary_int32_borrow
python3 scripts/build-api-docs.py --check
```

- The default C# suite passes 203 checks. The dedicated extended-out command is a
  separate check: real .NET execution, snapshot signatures, scalar/generic stores,
  malformed return-out metadata and writer rejection of unassigned outputs.
- The full Rust nominal suite passes 127 tests.
- Authored Main, Generic, Boolean and Reference entries return 42 in both engines.
  Boolean and reference cases check non-default output values. Invalid return-out
  metadata is rejected; changing the called Forward declaration to ref causes the
  verifier to reject the uninitialized caller local.
- Raven Library.rvn and Consumer.rvn compile separately. The consumer imports only
  the artifact and executes output forwarding and ref reading; local Copy<int>
  exercises generic output storage. Both return 42 in both engines.
- The previous primitive-name borrow rejection was an implementation profile limit,
  not required semantics. Its regression now requires successful ordinary ref
  compilation; actual execution is covered above.
- Raven NeoClrProfileTests passed 25 before and after the change. The new driver
  probe specifically covers emission; those profile tests are not emission proof.
- No guest API signatures changed. Host XML/manual API documentation is updated;
  API source/reference fingerprints pass. No unrelated website build.

Stable binary fixtures are in tests/fixtures/cli-out. SHA-256 hashes identify the
final inputs. See the adjacent logs for counts and outputs.

## Next migration boundary

The full source-core project from the previous slice was copied to
`target/cli-out-20261121/full-core/full-core.rvnproj`, then compiled with
`rvnc neoclr --project <project>`. It advances past Result.TryGetOutput and now
reports `extended CLI instruction outside profile: array.length`. Persist this
with standard ldlen next. Full-core compilation/execution, remaining migration
coverage and the default-format switch are still open; this slice does not claim
completion of the overarching goal.
