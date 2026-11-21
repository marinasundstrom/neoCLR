# Function result projection persistence — 2026-11-21

Required #Nex feature 0x2000 enables signature tag 0x55 with a VAR/MVAR operand. Existing
FunctionReturn type expressions survive signatures and standalone TypeSpecs; concrete
specialization uses existing runtime semantics. This is not a whole-function dependent
method declaration or a new ordinary CLI capability.

Validation:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-function-returns fresh/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-functions fresh/regression
dotnet matching/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenFunctionReturns.dll samples/metadata-forwarding/function-returns/Consumer.rvn
cargo test --test cli_nominal_extended function_return_projections
cargo test -p neoclr-codegen --test linking cli_function_return_projections
python3 scripts/build-api-docs.py --check
```

C# checks retain open method/type result expressions, local signatures and nested
function-field signatures, with byte-identical snapshots and malformed operand rejection.
Authored ldtoken exercises both a direct projected TypeSpec and a nested function TypeSpec
containing a method-scoped projection. The fixture explicitly supplies System.Int32's
primitive declaration because ldtoken requires a nominal type identity; the minimal
host core alone does not provide it.

Two authored entry points and three Raven entry points return 42 in the interpreter
and native macOS arm64 engine. Raven covers method and generic-owner specialization
plus Boolean results. Runtime checks assert the imported internal format is 6, preserve
open FunctionReturn nodes and reject removal of the operand's function constraint.
Malformed tests reject concrete non-variable operands, wrong scopes/ordinals and missing
required features. Existing structural function metadata regression and API fingerprints
pass. An initial native invocation had an incorrect local SDKROOT; the corrected command
above passes with the normal macOS SDK.

The loader initially retained its default native format 5, which correctly caused the
runtime to reject projection nodes. Projection-bearing images now select the existing
format-6 native contract; PE/CLI container version and language semantics are unchanged.
Guest API signatures and rendered snapshots are unchanged. The host manual documents
expanded persistence for existing FunctionReturn APIs.

Full source-core retry with
`rvnc neoclr --project target/cli-function-returns-20261121/full-core/full-core.rvnproj`
passes the ReturnType<!!0> signature gate and reaches
`System.ErrorExtensions.WithContext (generic type constraints)`.
This is emission progress; full-core execution/default-format gates remain open.
