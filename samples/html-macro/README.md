# Query an HTML literal

The sample builds a form with `html!`, checks a boolean attribute on a void
element, and reads interpolated values from the option. Its label contains
an ampersand and angle brackets.

With `NeoClrBundleRoot` set to the development bundle, run from this directory:

```sh
"$NeoClrBundleRoot/bin/rvnc" neoclr --project HtmlMacroDemo.rvnproj \
  --run "$NeoClrBundleRoot/bin/neoclr" --execution interpreter
```

A successful run prints `Tea & <coffee>`.
