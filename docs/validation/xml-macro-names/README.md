# Namespace scope in XML literals

Build `XmlMacroNames.rvnproj` and run the resulting assembly on the
interpreter and JIT. Exit code zero confirms that the serialized tree retains
expanded element and attribute names after parsing. The fixture covers a
declaration following its first use, default namespace inheritance and reset,
prefix shadowing and restoration, an entity reference in a namespace URI, and
the predefined `xml` prefix.

The handwritten lookup reuses an `XmlNamespace` for two names. It also checks
ordinal namespace equality and hashing, the empty namespace, invalid local
names, invalid XML characters, and the reserved namespace-declaration URI.

The negative fixture in `diagnostics/` checks the source tree, start and
length of each unbound identifier in a bare attribute, an interpolated
attribute, element content and a compound content splice. Run from this
directory with `NeoClrBundleRoot` set and `RavenCompilerDir` pointing to the
directory containing the native-capable .NET 11 Raven compiler:

```sh
dotnet run --project diagnostics/CheckSpans.csproj -p:RavenCompilerDir="$RavenCompilerDir" -- diagnostics/XmlSpliceDiagnostics.rvnproj
```
