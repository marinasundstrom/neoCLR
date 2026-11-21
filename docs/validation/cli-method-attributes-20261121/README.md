# Method attributes in extended CLI — 2026-11-21

Bounded migration slice on neoCLR/Raven main. Standard CustomAttribute rows now use
MethodDef HasCustomAttribute parents (tag 0) for ordinary methods and module-level
functions. Existing fixed/named payload forms, ownership checks and limits are reused.
There is no new extension flag or stream and no source semantic change.

Validation commands:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-method-attributes fresh/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/regression
dotnet matching/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenMethodAttributes.dll samples/metadata-forwarding/method-attributes/Consumer.rvn
cargo test --test cli_nominal_extended attribute
cargo test -p neoclr-codegen --test linking cli_method_attributes
python3 scripts/build-api-docs.py --check
```

The authored check verifies local method/function attribute fixed and named values,
read-only C# views, byte-identical snapshots, ordinary and extended-image CLR controls,
and nil-parent rejection. A local marker constructor would divide by zero for the
stored payload; inspection and both consumers return normally with result 42.
The external ObsoleteAttribute fixture checks retained constructor identity and payload
in the runtime reader and actual CLR CustomAttributeData. It is separate from the
executable fixture because the minimal runtime test core has no ObsoleteAttribute
supplier; this slice does not claim external-attribute linking against that stub.

Raven's sample annotates both a global function and a class method. Metadata inspection
retains their ownership and payload; Main returns 42 in interpreter and native macOS
arm64 execution. No Raven source change or Runtime Contract configuration change was
needed, only the matching metadata DLL beside the compiler.

Existing rejection tests incorrectly treated MethodDef row 1 (coded value 32) as
unsupported under the expanded profile. They now test nil MethodDef instead; out-of-range
parents, malformed constructors and blobs remain rejected. Existing type/assembly/module
attribute cases remain covered by the attribute-focused regression filter.

Full-core retry:
`rvnc neoclr --project target/cli-method-attributes-20261121/full-core/full-core.rvnproj`
passes String.GetUtf8ByteCount's Obsolete attribute and reaches
`System.Runtime.Reflection.FunctionReflection.Invoke (generic category constraints)`.
Full-core execution and default-format qualification remain open. Arbitrary attribute
argument forms and general return/parameter/member owners are subsequent gaps.
Guest API signatures/rendered snapshots are unchanged; the host manual documents the
existing method attribute API's expanded persistence support and fingerprint checks pass.
