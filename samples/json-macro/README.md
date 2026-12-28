# Query a JSON literal

Build a contact and read its name and second visit through the JSON node API. The sample prints `Ada "A"` and `3`.

From this directory, with `NeoClrBundleRoot` set to the development bundle, run

```sh
dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr \
  --project JsonMacroDemo.rvnproj --run "$NeoClrBundleRoot/bin/neoclr" --execution interpreter
```

Use `--execution jit` for the JIT. The [macro project](../../tools/macros/Raven.Macros.NeoClr/README.md)
runs in the compiler. The application uses the nodes from `System.Data.dll`.
