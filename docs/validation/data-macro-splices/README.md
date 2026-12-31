# JSON, XML and HTML splice diagnostics

This fixture compiles invalid Raven source against the native neoCLR references
and checks each unbound-name diagnostic for its source tree, identifier start
and identifier length. The JSON cases cover a bare value, an operand inside a
braced expression, and interpolation in a quoted string. The XML and HTML cases cover
attributes and element content. The fixtures reuse names to catch diagnostics
attributed to the wrong file.

From this directory, set `NeoClrBundleRoot` to the development bundle and
`RavenCompilerDir` to the directory containing the native-capable .NET 11
Raven compiler, then run

```sh
dotnet run --project CheckSpans.csproj -p:RavenCompilerDir="$RavenCompilerDir" -- DataSpliceDiagnostics.rvnproj
```
