# Build a neoCLR project with raven.toml

The SDK looks for `raven.toml` when you run `neo build` or `neo run`. A small application needs just the manifest and a Raven source file. Create a directory named `Shipping` and save both files there.

**raven.toml**

```toml
{{SHIPPING_MANIFEST}}
```

**Main.rvn**

```raven
{{SHIPPING_PROGRAM}}
```

With the SDK's `bin` directory on your path, run these commands from `Shipping`.

```sh
neo build
neo run
```

The build produces `bin/neoclr/Shipping.dll`. The program creates an HTTP result and prints its status code, `201`.

## Read the manifest

In `[project]`, `name` sets the output assembly name and `version` identifies your project's version. Set `target = "neoclr"` to select the native runtime. Use `type = "executable"` for an application or `type = "library"` for a library.

In `[dependencies]`, each key names a module supplied by the SDK. Quote dotted names and give the exact module version. Shipping's own version and its Neo.Web dependency version are independent. The build reports a missing module or version mismatch before compiling the application.

In `[build]`, `optimize = true` enables compiler optimizations. Omit `sources` to discover Raven source files beneath the project directory. To share files or reference another local project, list the paths relative to this manifest.

```toml
[build]
sources = ["Main.rvn", "../shared/Shipment.rvn"]
project-references = ["../ParcelTools/raven.toml"]
```

See [Build a Raven library](build-a-library.md) for a complete library and consumer, or the [Raven manifest field reference](https://marinasundstrom.github.io/raven/tools/toml-projects.html) for prebuilt assemblies, host plugins and source patterns.

## Choose a project

| Current directory or command | Project selected |
| --- | --- |
| Contains `raven.toml`, including alongside XML projects | `raven.toml`. A malformed manifest produces an error. |
| Contains one `.rvnproj` and no `raven.toml` | The XML project. |
| Contains several XML projects and no `raven.toml` | Supply a path with `--project`. |
| `neo run --project ../Echo/Echo.rvnproj` | The specified project. The same override works with `neo build`. |

TOML and XML projects use the same neoCLR SDK resolver. See [Run Echo](../try/#run) for an example from the SDK.

For a project with separate application, test and benchmark folders, see [Structuring a project](structuring-a-project.md).
