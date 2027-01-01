# Create a Raven app and reference libraries

Use the Raven compiler to build a console app that converts 36 km/h to metres per second. It uses Neo Units from the installed SDK. The commands below use the development SDK. For the published SDK, see the [Preview 25 XML project instructions](../try/#run).

## Create the app

Create a directory named `Trip` and save this program as `Main.rvn`:

```raven
import System.*
import Neo.Units.*

func Main() {
    let speed = Speed.FromKilometersPerHour(36m)
    Console.WriteLine(speed.ToString())
}
```

Beside it, create a [`raven.toml` manifest](toml-projects.md) for the development SDK.

```toml
[project]
name = "Trip"
type = "executable"
target = "neoclr"

[dependencies]
"Neo.Units" = "0.1.0-preview.25"
```

From `Trip`, build and run the app:

```sh
neo run
```

The output is `10 m/s`. For other conversions and display formats, see [Units of measurement](../features/units/).

## Choose a project or assembly reference

In the `[build]` table, use `project-references` for a source project or
`references` for a compiled DLL. Both resolve paths relative to `raven.toml`.

For either path below, use the [ParcelTools example library](build-a-library.md). Add `import ParcelTools.*` to `Main.rvn` and this line inside `Main`:

```raven
Console.WriteLine(Weights.GramsPerKilogram())
```

When you run the app, expect a second line of output: `1000`.

### Reference another Raven project

Place the `ParcelTools` project beside the `Trip` directory. Add this table to the app manifest:

```toml
[build]
project-references = ["../ParcelTools/raven.toml"]
```

From `Trip`, run `neo build`. Raven builds the library and stages its DLL in the app output.

### Reference a third-party DLL

Use a neoCLR assembly built for a compatible SDK.

Put `ParcelTools.dll` in `Trip/lib/` and select it in the app manifest:

```toml
[build]
references = ["lib/ParcelTools.dll"]
```

If the DLL references other private assemblies, put those DLLs beside it in `lib/`. Run `neo build` from `Trip` to stage the private dependencies.

<a id="run-from-a-relocated-directory-development-sdk"></a>

## Run from a relocated directory

For either reference form, copy the **entire** `Trip/bin/neoclr` directory to a new location. It contains `Trip.dll`, the private libraries and `Trip.deps.json`. Open a terminal in the copy and run:

```sh
neo Trip.dll
```

You should see `10 m/s` and `1000` on separate lines. The manifest locates the private libraries relative to the app. Neo Units and the other shared framework libraries come from the installed SDK. To use the interpreter, run `neoclr --interpreter Trip.dll`. In Preview 25, launch the copy with `neoclr run Trip.dll`.

If you are upgrading from Preview 24, rebuild the app with the Preview 25 compiler to produce the manifest and stage its dependencies.
