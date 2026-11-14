# Extended CLI intersection validation — 2026-11-14

The C# metadata API now persists structural intersections over empty local nominal
interfaces. Standard interface TypeDefs and CLASS/TypeDefOrRef operands are combined
with neoCLR signature code `0x52` and required feature bit `0x8`. No synthetic
intersection TypeDef, changed Object/ValueType hierarchy or introspection contract.

Commands (macOS arm64; SDKROOT MacOSX26.2.sdk, XcodeDefault toolchain first in PATH):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-intersections /tmp/intersection-final
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --no-build -- --extended-cli /tmp/tuple-after-intersection
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --no-build -- --extended-unions /tmp/union-after-intersection
cargo test --test cli_intersection --test cli_union --test cli_extended --test cli_nominal
cargo test -p neoclr-codegen --test linking extended_cli_
python3 scripts/build-api-docs.py --check
```

- [C# metadata](metadata-api.log): author/read interfaces and intersection signatures,
  reversed constituent identity, immutable byte preservation; reject bad arity,
  primitive constituents, invalid type tokens, invalid interface flags, missing
  feature bit and unsupported interface members. Existing
  [tuple](tuple-regression.log) and [union](union-regression.log) checks pass.
- [Runtime](runtime.log): **18 tests pass**: three intersection, three union, six
  tuple/import and six nominal tests. The new host calls the CLI library with an
  object implementing both interfaces, verifies reference equality on return and
  reads its field value 42. Duplicate constituents normalize to the existing nominal
  interface identity. Malformed declarations/signatures fail. Nominal tests retain
  existing class/struct ancestry checks.
- [Native](native.log): **three tests pass**, including tuple, both union alternatives
  and the intersection consumer. The same intersection identity/field checks return
  42 in compiled arm64 with the established core and reference-arena host.
- [API reference](api-snapshot.log): fingerprint check passes; host profile and XML
  summaries updated. Website coverage reviewed; no unrelated website build.

The intersection producer contains local empty interfaces and its namespace-level
identity function. A native-format host supplies the concrete implementing class;
this does not qualify C# extended output for class/interface implementation edges,
external interface TypeRefs, interface members or general TypeSpec rows. Existing
Raven defaults and Runtime Contract settings remain unchanged. The existing APIs
continue to represent structural identity; direct TypeInfo invocation is not a new
coverage claim in these persistence tests.

Test setup was corrected to clear stale host definition indexes after substituting
CLI-owned interfaces and to use the existing explicit constructor contract for
native reference allocation. No runtime semantic changes were needed.
