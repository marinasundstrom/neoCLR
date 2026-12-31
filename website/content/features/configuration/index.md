# Configuration: providers and hierarchical settings

> **Preview availability** — The Neo Web settings example uses the development SDK.

A configuration builder reads settings from sources in registration order. When
two sources supply the same key, the later one wins. Other keys keep their
values. Consumers read a colon-delimited path such as `Greeting:Name` without
needing to know which provider supplied it.

<a id="try-it"></a>
<a id="environment-overrides-development"></a>

## Override a JSON setting with an environment variable

The `ConfigurationIntro` sample registers its JSON file first and prefixed
environment variables second:

```raven
{{CONFIGURATION_PRECEDENCE_SAMPLE}}
```

Build the sample, then run these commands from `samples/extensions`, where
`appsettings.json` sets `Greeting:Name` to `Ada`:

```sh
../../target/configuration-intro/app
NEOCLR_Greeting__Name=Grace ../../target/configuration-intro/app
```

The first invocation prints `Ada` when the variable is unset. The second prints
`Grace`. The environment provider strips `NEOCLR_` and translates the double
underscore to a colon, so both sources supply exactly the same key. The JSON
file still supplies `Localization:Directory`. The expression `?? "world"` is
the application's default when the setting is null or absent.
[Build the sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md#introductory-examples)
· [Environment provider](/docs/configuration.html#environment-variables)

<a id="toml-configuration-development-after-preview-20"></a>

## Choose defaults for a web application

Neo Web reads optional `appsettings.toml`, optional
`appsettings.{Environment}.toml`, then unprefixed environment variables.
The web sample shows how one setting changes across those layers:

| Active sources | Value read for `Greeting` |
| --- | --- |
| Base `appsettings.toml` | `Hello` |
| Base and `appsettings.Development.toml` | `Welcome` |
| Both files and a process variable `Greeting=Hi` | `Hi` |

The development file changes the greeting and logging settings. It omits
`Server:Port`, so the base file still supplies `8080`. Standalone applications
choose their own providers with `AddTomlFile`, `AddJsonFile` and
`AddEnvironmentVariables`. [Web sample settings](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web)
· [Neo Web configuration defaults](/features/neo-web/#default-application-settings)

<a id="watching-configuration-files-development"></a>
<a id="reload-appsettings.json"></a>

## Observe an edit without restarting

Run the extensions demo with `--watch` and change `Greeting:Name` in
`appsettings.json`. The same service reads the updated name on its next greeting.
The demo enables `reloadOnChange` for JSON and keeps the event loop running.
After a 250 ms quiet period the provider attempts to load the edit. If the file
contains malformed JSON, readers keep the last valid settings and
`LastReloadError` exposes the cause. Disposing the root stops the watcher.

Reload explicitly to reread TOML settings or take a fresh snapshot of the environment. [Run the watch example](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md#observe-configuration-changes)
· [Reload and errors](/docs/configuration.html#automatic-reload)

<a id="typed-options-development"></a>

## Read settings as typed options

In OptionsIntro, a greeting service reads `OptionsMonitor<AppSettings>.CurrentValue`
each time it prints a message. The sample reads the singleton and scoped values
before it edits the configuration, then triggers a reload:

```raven
{{OPTIONS_RELOAD_SAMPLE}}
```

Before reload, all three views return `Hello from options`. Afterwards the
monitor returns `Updated`. The singleton and the snapshot already read in the
original scope still return `Hello from options`. A snapshot read in a new
scope returns `Updated`. The edit uses the sample’s in-memory provider, so the
next run starts with the same JSON file. [Compare the readers and see the full output](/docs/options.html#read-a-greeting-before-and-after-reload) · [OptionsMonitor API](/docs/api/Neo/Options/OptionsMonitor%601/index.html)
