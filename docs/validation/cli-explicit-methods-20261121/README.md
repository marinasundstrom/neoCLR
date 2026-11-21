# Explicit interface MethodImpl persistence — 2026-11-21

Standard table 0x19 links TypeDef owners, private concrete MethodDef bodies and
local nongeneric interface MethodDef declarations. Dotted body names are retained.
The existing C# mappings materialize on extended read; Rust declarations carry the
existing interface_implementations references. Runtime dispatch is unchanged.
Readers check ownership, implemented interface membership, matching signatures,
private/final/virtual/newslot shape and unique slots. C# also checks orphan rows.

Validation:
- dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
  --extended-explicit-methods target/cli-explicit-20261121/authored:
  authoring, C# mapping inspection, exact snapshot roundtrip, actual CLR dispatch
  and rejection of a duplicated MethodImpl row.
- Raven neoclr --extended-cli --library --core-reference
  api-docs/reference/NeoCLR.CoreProbe.dll compiles
  samples/metadata-forwarding/explicit-interfaces/Consumer.rvn.
- cargo test --test cli_nominal_extended explicit_interface: two tests pass.
  Authored Main and Raven Example.Main/Other return 42. Two mapping records are
  retained and duplicate mappings are rejected.
- cargo test -p neoclr-codegen --test linking cli_explicit_interface: those three
  entry points return 42 in native execution on macOS arm64.
- python3 scripts/build-api-docs.py --check: matching fingerprints pass.

Both interfaces expose the same method signature but dispatch to distinct bodies.
No compiler source or Runtime Contract settings change. The compiler used the
rebuilt metadata DLL. Local MethodDef declarations are supported; constructed
generic/imported declaration MemberRefs and static mappings remain separate gaps.
This does not replace or redesign native explicit mapping semantics.

Full source-core retry at target/cli-explicit-20261121/full-core/full-core.rvnproj
passes MemoryStream.SyncInputStream.Read and reaches:
extended callable binding requires a nongeneric global static target.
Full-core execution/default-format qualification remains open. Guest signatures
and the native rendered API archive are unchanged; the host manual documents the
expanded persistence support for existing mapping APIs.
