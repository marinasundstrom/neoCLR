# Function-category generic constraints — 2026-11-21

The existing native `where T: func` contract now persists through required #Nex
feature 0x1000, whose entries point to standard GenericParam tokens. Type and method
parameters retain ordinary table rows/flags. No internal FunctionType bit is emitted
as CLI AllowByRefLike. Existing generic constraint enforcement remains authoritative.

Validation:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-function-constraints fresh/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/nominal
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-method-categories fresh/methods
dotnet matching/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenFunctionConstraints.dll samples/metadata-forwarding/function-constraints/Consumer.rvn
cargo test --test cli_nominal_extended function_constraints
cargo test -p neoclr-codegen --test linking cli_function_constraints
python3 scripts/build-api-docs.py --check
```

C# authoring checks exact immutable snapshot persistence for method/type categories,
zero CLI flags and rejection of nil extension tokens/conflicting CLI category flags.
The existing generic declaration/method-category regressions now admit FunctionType
through this extension instead of expecting blanket rejection; standard category/CLR
controls still pass. Ordinary .NET has no equivalent structural-function-only category,
so CLR execution is not claimed for the extended constraint itself.

Authored and Raven Echo<T> forward a structural function value under `T: func`; Main
invokes it and returns 42 in the interpreter and native macOS arm64 engine. Runtime
inspection checks both method and class constraints. A non-function Int32 substitution
is rejected by constraint validation. Additional mutations reject nil/out-of-range/wrong-
table/duplicate tokens, unmarked extension data and ordinary-category or AllowByRefLike
flag collisions. The runtime's normalized type names omit CLI arity suffixes; assertions
use the native name rather than assuming the persisted name is retained verbatim.

The compiler uses existing function-category emission and Runtime Contract settings,
with only its adjacent metadata DLL refreshed. Full-core retry with
`rvnc neoclr --project target/cli-function-constraints-20261121/full-core/full-core.rvnproj`
passes the FunctionReflection.Invoke constraint gate and reaches:
``extended reference.test requires a local class/interface or core Object: System.Runtime.InteropServices.Ptr`1<!0>``.
This is emission progress, not full-core execution or default-format qualification.

See the format document for the exact record layout and .NET flag comparison.
No guest API signature or rendered API snapshot changed; the host manual documents
expanded persistence for the existing constraint API.
