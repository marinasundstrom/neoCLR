# Query a JSON literal

Build a contact and read its name and second visit through the JSON node API. The sample prints `Ada "A"` and `3`.

From this directory, run the [manifest](raven.toml) with the development SDK.

```sh
neo run --interpreter
```

Use `neo run` for the JIT. The [macro project](../../tools/macros/Raven.Macros.NeoClr/README.md)
runs in the compiler. The application uses the nodes from `System.Data.dll`.
