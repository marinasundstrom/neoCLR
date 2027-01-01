# Query an XML literal

Build a contact in `urn:contacts`, query its work phone with a different XPath prefix, and print its text and serialized XML. The sample reads the XML back and checks the element names and unqualified ID attribute.

From this directory, run the [manifest](raven.toml) with the development SDK.

```sh
neo run --interpreter
```

Use `neo run` for the JIT. The [macro project](../../tools/macros/Raven.Macros.NeoClr/README.md)
runs in the compiler. The application uses the nodes from `System.Data.dll`.
