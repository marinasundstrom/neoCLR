# Method attributes (development)

`Consumer.rvn` annotates a module-level function and a class method. Inspecting their
fixed/named metadata must not run the marker constructor, which would divide by zero.
`Main` calls the annotated class method and returns 42 in both engines.

```sh
dotnet /path/to/matching/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/System.Runtime.dll \
  -o /fresh/RavenMethodAttributes.dll Consumer.rvn
```

See [validation](../../../docs/validation/cli-method-attributes-20261121/README.md).
