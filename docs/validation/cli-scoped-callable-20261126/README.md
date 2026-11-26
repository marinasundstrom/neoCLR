# Enclosing method scope in structural Invoke — 2026-11-26

The full-core trace identifies callable Invoke MemberRef decoding, not a generic method
declaration. Its owner TypeSpec already contains MVARs, and its ordinary instance
signature is checked byte-for-byte against that shape. The C# reader now reuses that
parsed shape rather than reparsing with zero method arity. Rust checks the signature
with bounded enclosing MVARs and retains executable use-site scope validation.

The authored baseline fails at this same read path. Apply<U>((U)->U, U) now invokes
Roundtrip<U>, which constructs/reads Box<U>. The Raven equivalent compiles unchanged
semantics. Both images return 42 in both engines. Exact snapshot passes; the ordinary
CLI projection (graph.Write, not the structural extended image) passes the CLR control.
WrongScope retains the previous invalid GENERICINST test. WrongCallableScope mutates
both the function owner and Invoke signature consistently to MVAR 1 in an arity-one
caller; executable loading/verification rejects it. No new generic Invoke definition,
writer encoding, compiler source or Runtime Contract change.

Full System.Runtime source emission succeeds with the existing full-core project and
newly supplied marker declarations from prior slices. The source manifest and emitted
image checksum are recorded. This qualifies compiler/writer/readback only: full-core
runtime loading, verification, execution, dependent library emission and default-format
migration are still open. Do not treat the small callback fixtures as those broader gates.

Commands with repository SDK environment and matching metadata DLL/PDB in Raven driver:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-method-scoped-owner /tmp/scoped-callable-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/method-scoped-owner/Consumer.rvnproj
cargo test --test cli_nominal_extended method_scoped_constructed_owner
cargo test -p neoclr-codegen --test linking cli_method_scoped_constructed_owner
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-method-bounds-20261121/full-core/full-core.rvnproj
python3 scripts/build-api-docs.py --check
```

Copy fixture outputs into tests/fixtures/cli-method-scoped-owner before Rust checks.
API fingerprints pass; no guest API change or website build. Compiler discrepancies
remain owned by the eventual Raven bootstrapping integration handoff after migration.
Existing structural function/CLI generic scope research is reused; no new semantics.
