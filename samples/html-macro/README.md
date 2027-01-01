# Query an HTML literal

The sample builds a form with `html!`, checks a boolean attribute on a void
element, and reads interpolated values from the option. Its label contains
an ampersand and angle brackets.

From this directory, run the [manifest](raven.toml) with the development SDK.

```sh
neo run --interpreter
```

A successful run prints `Tea & <coffee>`.
