# Parameter arrays in extended CLI — 2026-11-21

The existing SetParameterArray contract now persists through ordinary Param and
CustomAttribute rows. System.ParamArrayAttribute uses a parameterless instance
constructor (20 00 01) and empty payload (01 00 00 00). The final parameter must
be a by-value vector; physical signatures and call instructions are unchanged.
C# inspection exposes ParameterArrayIndex, and image snapshots retain the attribute.
The Rust loader validates the marker; expansion remains the compiler's job. This
does not add a parameter custom-attribute reflection API to the guest runtime.

Validation:
- dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
  --extended-parameter-array target/cli-params-20261121/authored:
  metadata authoring, loaded facade, exact snapshot roundtrip, actual CLR reflection
  and execution, and rejection of a marker on return Param sequence zero.
- Raven neoclr --extended-cli --library --core-reference
  api-docs/reference/NeoCLR.CoreProbe.dll compiles
  samples/metadata-forwarding/parameter-arrays/Consumer.rvn.
- Compile Imported.rvn with the same options plus --reference to RavenParameterArrays.dll.
  Imported expansion proves the C# metadata reader preserves the marker.
- cargo test --test cli_nominal_extended cli_parameter_array: two tests pass;
  three executable consumers return 42 and a malformed return marker is rejected.
- cargo test -p neoclr-codegen --test linking cli_parameter_arrays: authored,
  Raven local, and Raven imported consumers return 42 on macOS arm64.
- python3 scripts/build-api-docs.py --check: matching fingerprints pass.

Raven tests cover zero arguments, expanded arguments, and passing an existing array.
The fixture helper derives core ownership from the provider rather than assuming
the import consumer's first AssemblyRef is core; that first reference is its provider.
No compiler source or Runtime Contract selection changes were required.

Full source-core retry at target/cli-params-20261121/full-core/full-core.rvnproj
advances past CreateInstance's parameter-array metadata to TaskOutcome<T>.ToString's
unconstrained object.box !0. Source-core compilation/execution and the default-format
switch remain open. Arbitrary parameter custom attributes remain a distinct gap.
No public guest signatures or native rendered API snapshot changed.
