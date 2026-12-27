# Configuration: providers and hierarchical settings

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

With a development SDK, Neo.Web reads optional `appsettings.toml`, optional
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
· [Neo.Web configuration defaults](/features/neo-web/#default-application-settings)

<a id="watching-configuration-files-development"></a>
<a id="reload-appsettings.json"></a>

## Observe an edit without restarting

Run the extensions demo with `--watch` and change `Greeting:Name` in
`appsettings.json`. The same service reads the updated name on its next greeting.
The demo enables `reloadOnChange` for JSON and keeps the event loop running.
After a 250 ms quiet period the provider attempts to load the edit. If the file
contains malformed JSON, readers keep the last valid settings and
`LastReloadError` exposes the cause. Disposing the root stops the watcher.

The TOML provider supports explicit reload. The environment provider also takes
a new snapshot on explicit reload. [Run the watch example](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md#observe-configuration-changes)
· [Reload and errors](/docs/configuration.html#automatic-reload)

<a id="typed-options-development"></a>

## Read settings as typed options

Use `Neo.Options` when a consumer needs a settings object. In the
`OptionsIntro` sample, `Options` retains the initial value,
`OptionsSnapshot` retains a value within a scope, and `OptionsMonitor` provides
the replacement value after reload. [Options sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/OptionsIntro)
· [Options API](/docs/options.html)
