# Raven forwarding through extended CLI metadata

Development sample, 2026-11-14. Both sources are compiled by Raven main targeting
neoCLR. `Forward.rvn` forwards a nested tuple; `ForwardUnion.rvn` forwards either
Int32 or Boolean. Their dependencies are the C#-authored TypeSpec fixtures; no
synthetic tuple/union nominal carrier is introduced. Argument name `value` persists
in an ordinary Param row. Source semantics and native output defaults are unchanged.

Build Raven main against the matching neoCLR metadata project, then select the new
persistence path explicitly (output paths must not already exist):

```sh
dotnet /path/to/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/bundle/lib/System.Runtime.dll \
  --reference tests/fixtures/cli-typespec/tuple-library.dll \
  -o /fresh/output/TupleConsumer.dll samples/metadata-forwarding/Forward.rvn

dotnet /path/to/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/bundle/lib/System.Runtime.dll \
  --reference tests/fixtures/cli-typespec/union-library.dll \
  -o /fresh/output/UnionConsumer.dll samples/metadata-forwarding/ForwardUnion.rvn
```

The checked-in compiler outputs are in `tests/fixtures/raven-extended-cli`. Runtime
hosts construct the input values, call these Raven functions and verify the results:

```sh
cargo test --test raven_extended_cli
cargo test -p neoclr-codegen --test linking raven_extended_cli_forwarders
```

The tuple host reads all three integers and returns 84. Both union alternatives
return 42. Execution is qualified in the interpreter and compiled arm64 host.
[Evidence and compiler hashes](../../docs/validation/raven-extended-cli-20261114/README.md).

These are libraries, not standalone applications. The bounded writer does not yet
admit general bodies or explicit Raven logical-module manifests, so the sources
use global functions calling namespaced dependency functions. Namespaced imported
functions are supported; dropping a source namespace/module declaration's manifest
is not. Project-format selection, general tuple construction, parameter defaults,
nullable annotations and external interface references remain subsequent work.
The porting branch is not used or modified.

## Vector arrays

`ForwardArray.rvn` forwards `int[]` through `Example.Arrays.Echo` and `int[][]`
through `Example.Arrays.EchoJagged`. Build its supplier
with the metadata test driver's `--extended-arrays tests/fixtures/cli-arrays`, then:

```sh
dotnet /path/to/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/bundle/lib/System.Runtime.dll \
  --reference tests/fixtures/cli-arrays/array-library.dll \
  -o /fresh/output/ArrayConsumer.dll samples/metadata-forwarding/ForwardArray.rvn

cargo test --test cli_arrays
cargo test -p neoclr-codegen --test linking extended_cli_array_forwarders
```

Mutation after forwarding is visible through the original reference (result 42).
The jagged case replaces an outer slot through the returned reference and observes
it through the original outer array. Both engines execute the Raven forwarders.
[Jagged-import validation](../../docs/validation/raven-jagged-imports-20261114/README.md);
[earlier metadata qualification](../../docs/validation/extended-cli-arrays-20261114/README.md).
