# Function result projections (development)

`Consumer.rvn` forwards ReturnType<T> through a function and a generic owner. Main,
Owner and Boolean return 42 after Int32/Boolean specialization in both engines.

```sh
dotnet matching/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/System.Runtime.dll \
  -o /fresh/RavenFunctionReturns.dll Consumer.rvn
```

See [validation](../../../docs/validation/cli-function-returns-20261121/README.md).
