# Source-owned Object in extended CLI

`Object.rvn` defines the existing neoCLR abstract root and its three required slots.
`Consumer.rvn` derives Item implicitly from that root, overrides GetHashCode and
invokes it through an object-typed variable. RootValue returns 42. The type annotation
is intentional: it exercises root-typed virtual dispatch.

With the matching Raven compiler and metadata API:

```sh
dotnet compiler/rvnc.dll neoclr --extended-cli --library --source-object-root \
  --core-reference api-docs/reference/NeoCLR.CoreProbe.dll \
  -o fresh/RavenObjectRoot.dll \
  samples/metadata-forwarding/object-root/Object.rvn \
  samples/metadata-forwarding/object-root/Consumer.rvn
```

The runtime host loads this as a library, with an empty System seed, and explicitly
selects its System.Object identity. A separate test application calls RootValue;
see tests/support/cli_nominal_extended.rs. The interpreter and native codegen tests
use the persisted C# and Raven fixtures. The sample is a bounded source-root contract,
not a replacement for or qualification of the complete System.Runtime library.
