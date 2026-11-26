# Source-owned enum foundation

Build `EnumFoundation.rvnproj` with the matching Raven neoCLR driver. This bounded
source-core fixture owns Object, ValueType, Enum and its minimal primitive types;
it does not import a probe core. RootValue returns 42 from a concrete enum value.
The minimal declarations support this persistence test, not a usable core library.

```sh
dotnet compiler/rvnc.dll neoclr --project samples/metadata-forwarding/enum-foundation/EnumFoundation.rvnproj
```

The interpreter and native tests select the persisted source-owned Object root.
See [qualification](../../../docs/validation/cli-enum-foundation-20261126/README.md).
