# Function-only generic parameters (development)

`Consumer.rvn` preserves existing `where T: func` constraints on a method and a generic
class. Main binds Answer, forwards its structural function value through Echo and
invokes the returned value, producing 42 in both engines.

```sh
dotnet matching/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/System.Runtime.dll \
  -o /fresh/RavenFunctionConstraints.dll Consumer.rvn
```

See [validation](../../../docs/validation/cli-function-constraints-20261121/README.md).
