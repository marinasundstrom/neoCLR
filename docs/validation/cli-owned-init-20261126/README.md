# Source-owned init modifiers — 2026-11-26

Full-core tracing identifies IsExternalInit modreq emission through CoreScope as the
remaining self AssemblyRef path. Added the production empty public static marker and
local TypeDef modifier encoding. Both readers retain recognition of external TypeRefs
and now accept the matching local TypeDef. No setter/lifetime semantics redesign.

The owned authored fixture explicitly invokes its init setter in a constructor,
reads 42 and feeds the existing struct/enum result. It checks IsInitOnly, exact snapshot,
no AssemblyRefs, the TypeDef modifier tag and rejection of a wrong local Object marker.
Rust also rejects that malformed image. The Raven fixture links the production marker
and initializes Reference.Value via an object initializer, then returns 42 through the
struct/enum path. Both fixtures pass in both execution engines. Existing external init
controls (including CLR execution, constructed setters and malformed modifiers) pass
in the authoring check and the Rust reader/execution check.

Raven compiler discrepancy for eventual handoff: assigning Value = 42 directly in
Reference's init() constructor reports RAV0200, despite properties-and-events.md
explicitly allowing constructor initialization. Reproduce by replacing the sample's
constructor stored = 0 with Value = 42 and its object initializer with Reference().
The supported object-initializer path validates persistence without changing Raven
semantics. Per author clarification, this discrepancy belongs to the eventual
Plan Raven branch bootstrapping integration task (01a18ea9-a19d-7bd2-a706-3ee0552107ad),
not a compiler fix in this task. No handoff has occurred yet.

Commands with repository SDK environment and matching metadata DLL/PDB in Raven driver:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-owned-bases /tmp/owned-init-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/owned-bases/OwnedBases.rvnproj
cargo test --test cli_nominal_extended implicit_owned_core_bases
cargo test -p neoclr-codegen --test linking cli_implicit_owned_core_bases
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-init-setters /tmp/owned-init-external
cargo test --test cli_nominal_extended init_setter_modifiers
dotnet docs/experiments/raven-target/bin/Debug/net11.0/Probe.dll --init-marker-reference api-docs/reference/NeoCLR.CoreProbe.dll /tmp/owned-init-reference.dll
python3 scripts/build-api-docs.py --refresh /tmp/owned-init-reference.dll --check
```

Copy authored and Raven images to tests/fixtures/cli-owned-bases before Rust checks.
The reference tool verifies the existing public static marker shape, then writes the
snapshot; no API binary/signature change was needed. New source fingerprints and API
marker documentation are refreshed. The broader reference regeneration limitations
remain documented in api-docs/README.md. No website build/publication.

Full-core retry uses target/cli-method-bounds-20261121/full-core/full-core.rvnproj and
now reaches unsupported GetCustomAttributesData declaration, owner 0x02000023, flags
0x1e6 with a body RVA. Full class-library execution and default-format migration remain
open. Existing CLI modreq research/contract is reused; no new signature encoding.
