# Query an XML literal

Build a contact in `urn:contacts`, query its work phone with a different XPath prefix, and print its text and serialized XML. The sample reads the XML back and checks the element names and unqualified ID attribute.

From this directory, with `NeoClrBundleRoot` set to the development bundle, run

```sh
dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr \
  --project XmlMacroDemo.rvnproj --run "$NeoClrBundleRoot/bin/neoclr" --execution interpreter
```

Use `--execution jit` for the JIT. The [macro project](../../tools/macros/Raven.Macros.NeoClr/README.md)
runs in the compiler. The application uses the nodes from `System.Data.dll`.
