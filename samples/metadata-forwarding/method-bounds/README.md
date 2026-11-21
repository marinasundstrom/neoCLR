# Generic method bounds (development)

`Consumer.rvn` forwards a derived class through a class-constrained generic method,
and class/struct implementers through an interface-constrained method. Main, Interface
and Value each return 42.

```sh
dotnet matching/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/System.Runtime.dll \
  -o /fresh/RavenMethodBounds.dll Consumer.rvn
```

See [validation](../../../docs/validation/cli-method-bounds-20261121/README.md).
