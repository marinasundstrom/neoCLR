# Constructed value type tests (development)

`Consumer.rvn` boxes Payload<int> and matches/extracts its value, rejects Payload<bool>
as a different constructed type, and tests null through an open generic owner's static
method. Main, Mismatch, Null and Owner each return 42.

```sh
dotnet matching/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/System.Runtime.dll \
  -o /fresh/RavenConstructedIsinst.dll Consumer.rvn
```

See [validation](../../../docs/validation/cli-constructed-isinst-20261121/README.md).
