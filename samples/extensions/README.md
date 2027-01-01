# Configuration, DI, logging and localization together

`ExtensionsDemo` composes the default DI container, configuration, console logging and JSON
localization. It resolves a scoped GreetingService with Configuration, a typed logger and typed
localizer, reads Greeting:Name, formats the greeting, and logs it. Disposing the root provider disposes
its default logger factory and console provider. appsettings.json supplies Greeting:Name and Localization:Directory through
AddJsonFile. Run from this directory so the configuration and resource paths resolve.
AddConfiguration borrows the root, which is disposed after the DI container.
The supplied localizer factory
is caller-owned. Resources are read from `resources` relative to the working directory.

`ExtensionsConsumer` compiles the same application service using only System.Runtime
and the four Neo `.Abstractions` assemblies. It does not reference containers,
console providers or JSON providers. The executable compiles this source directly
alongside its composition entry point; the compile-only project demonstrates the
contract dependency boundary without introducing another deployment dependency.

From this directory, run `neo run --project src/ExtensionsDemo/raven.toml` with the development SDK.

To publish the native executable with the repository tools, start at the repository root:

```sh
python3 scripts/build-native-project.py \
  --project samples/extensions/src/ExtensionsDemo/ExtensionsDemo.rvnproj \
  --bundle target/neo-configuration-20261029/json-bundle/bundle \
  --aot target/debug/neoclr-codegen \
  --profile http \
  --output target/configuration-demo
```

The current development host profile `http` supplies the resource-file services;
this sample does not start a web server. The checked-in retention file keeps the
constructor metadata needed for DI and the typed logging/localization adapters.
Run from the sample directory:

```sh
cd samples/extensions
../../target/configuration-demo/app
```

Expected output:

```text
info: Examples.Extensions.GreetingService[0] Hej Ada! Logging and localization are composed through DI.
```

Compile the independent service contract consumer from the repository root:

```sh
dotnet /path/to/rvnc.dll neoclr \
  --project samples/extensions/src/ExtensionsConsumer/ExtensionsConsumer.rvnproj \
  --no-build-references
```

Build the runtime and Neo abstraction projects first using the matching compiler.
No application behavior depends on a service locator inside GreetingService;
all its dependencies are constructor parameters.

The JSON configuration provider uses the System.Data parser with comments and
trailing commas enabled, as demonstrated by appsettings.json. It accepts an initial
UTF-8 BOM and up to 1 MiB of input with 64 container levels. Value and container
entry counts are no longer capped at prototype sizes.

## Introductory examples

The four introductory projects are also shown on their feature and API pages:

| Project | Introduces | Example output |
| --- | --- | --- |
| DependencyInjectionIntro | Register and resolve a caller-owned instance | Hello from DI |
| LoggingIntro | Factory, console provider and category logger | info: Introduction[0] Hello from logging |
| LocalizationIntro | Swedish catalogue, enum label, and an order summary with combined number and date providers | `Belopp: 1·234.50, leverans: א׳ תשרי ה׳תשפ״ד` |
| ConfigurationIntro | appsettings.json and colon-key lookup | Ada |

With a development SDK selected through `NeoClrBundleRoot`, run `src/LocalizationIntro/run.sh interpreter` or `src/LocalizationIntro/run.sh jit` from this folder. The JIT runner retains the imported enum’s field descriptions and custom attribute data. It grants no field reads, writes or constructor invocation.

Build one from the repository root, substituting the project name as needed:

```sh
python3 scripts/build-native-project.py \
  --project samples/extensions/src/ConfigurationIntro/ConfigurationIntro.rvnproj \
  --bundle target/neo-configuration-20261029/json-bundle/bundle \
  --aot target/debug/neoclr-codegen --profile http \
  --output target/configuration-intro
cd samples/extensions
../../target/configuration-intro/app
```

ConfigurationIntro uses the shared appsettings.json. The other introductory
programs have no file dependencies. ExtensionsDemo shows all four services together.

### Observe configuration changes

Run ExtensionsDemo with `--watch` from this directory. It prints a greeting every
two seconds for 30 seconds. Edit `Greeting:Name` in appsettings.json while it runs;
the same DI-resolved service reads the reloaded value. Without `--watch`, it prints
once and does not start a watcher. Localization:Directory is a startup setting.
The sample disposes its service scope/container before the borrowed configuration
root; root disposal stops automatic reload. Background failures preserve valid data
and can be inspected through JsonConfigurationProvider.LastReloadError.

The entry point returns `Task<Result<(), InvalidServiceRegistrationError | ServiceBuildError | ServiceProviderDisposedError | RequiredServiceError>>` directly. DI failures
propagate with `?`; the native process adapter writes the error to stderr and exits
one. Successful completion exits zero. See [Result entry points](../../docs/native-result-entrypoints.md).

ConfigurationIntro also registers the optional environment provider after JSON.
Run with `NEOCLR_Greeting__Name=Grace` to print `Grace`; the `NEOCLR_` prefix is
removed, double underscores become colons and lookup ignores case. Dots and
single underscores remain literal. Without that variable the JSON value remains.

### File logging

`FileLoggingIntro` is a standalone app using `filelogging.json` and optional
`NEOCLR_` environment overrides. It appends an Information entry and a Warning
entry, filters Debug by default, and keeps the same logger across configuration
reload. Run from this directory; existing log content is preserved.

```sh
# From the repository root, using a current verified development bundle:
python3 scripts/build-native-project.py --profile http \
  --bundle /path/to/bundle --aot /path/to/bundle/bin/neoclr-codegen \
  --project samples/extensions/src/FileLoggingIntro/FileLoggingIntro.rvnproj \
  --output target/file-logging-intro
(cd samples/extensions && ../../target/file-logging-intro/app)
# Optional: choose another path and enable Debug through configuration.
(cd samples/extensions && NEOCLR_Logging__File__Path=/tmp/intro.log \
  NEOCLR_Logging__LogLevel__Default=Debug ../../target/file-logging-intro/app)
```

The `http` build profile supplies file services; this app opens no listener.
The provider queues asynchronous appends. The sample awaits factory.Stop before
Dispose and checks the provider's DroppedEntries count. Flush/Stop wait for accepted
writes to finish; they do not request durable fsync. Use AddFileSync explicitly for
blocking output. Queue size/byte limits are fixed at registration; Path and logging
thresholds continue to follow configuration reload.
## Typed options introduction

`OptionsIntro` loads `options.json` and `NEOCLR_` environment overrides, binds
AppSettings explicitly, and injects OptionsMonitor into GreetingService.
`services.AddGreeting(options => { options.Repeat = 3 })` is an application-specific
ServiceCollection extension that registers the options and their consumer together.
Its callback uses OptionsBuilder.Configure after binding, so code overrides apply
when initial or reloaded settings are created. Repeat stays 3 even if JSON or the
environment supplies another value.
The feature uses BindConfiguration("App") to resolve the configuration registered
by the host in DI; it does not take a Configuration parameter. The standalone Main
registers its root with AddConfiguration, which Neo.Web already does at Build.
See `GreetingServiceCollectionExtensions.rvn` for AddOptions, BindConfiguration and service
registration; GreetingService only receives its OptionsMonitor constructor dependency.
A reload
shows the difference between singleton cached options, an existing scoped snapshot,
a new scope and the current monitor value. It changes an in-memory provider and
leaves the JSON file untouched. DI owns monitor subscriptions; the configuration
root remains alive until after provider disposal.

```sh
python3 scripts/build-native-project.py --profile http \
  --bundle target/options-20261114/bundle \
  --aot target/options-20261114/bundle/bin/neoclr-codegen \
  --project samples/extensions/src/OptionsIntro/OptionsIntro.rvnproj \
  --output target/options-intro
cd samples/extensions
../../target/options-intro/app
```

Expected output with the checked-in file:

```text
Initial: Hello from options (3)
Reloaded: Updated
Current: Updated (3)
Cached: Hello from options
Existing scope: Hello from options
New scope: Updated
```

Set `NEOCLR_App__Greeting` to override the initial greeting. The code lambda takes
precedence over `NEOCLR_App__Repeat`.
See [the options contracts](../../api-docs/options.md).
