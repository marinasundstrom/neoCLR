---
title: Configuration
---
# Configuration (development)

Import `Neo.Configuration.*`. Reference `Neo.Configuration.Abstractions` for
consumer contracts; `Neo.Configuration` supplies defaults and DI integration.
Neither assembly depends on the default DI container.

| API | Members and behavior |
| --- | --- |
| Configuration | Mutable `[key: string]: string?`, GetSection(key), GetChildren(). Missing and explicit null both read null. Set writes every provider; an empty root faults on Set. |
| ConfigurationSection | Configuration plus Key, Path and mutable Value. Nonexistent sections are live objects; GetChildren returns immediate descendants. |
| ConfigurationRoot | Configuration plus Disposable, Providers and Reload(). Default roots load each provider on construction; dispose each disposable registration once per root lifetime. |
| ConfigurationBuilder | Sources snapshot, Add(source) returning the builder, Build() returning an independently owned root. |
| ConfigurationSource | Build(builder) creates a provider owned by the returned root. |
| ConfigurationProvider | `Find(key): Optional<string?>` distinguishes absence from present null; Set(key,value), Load(), `GetChildKeys(parentPath: string?): Sequence<string>`. Null parent means root; empty string denotes an empty section path. |
| ConfigurationEntry | Immutable Key and nullable Value, constructed with `(key, value)`. |
| DefaultConfigurationBuilder | Parameterless constructor. Stores sources; Build constructs and loads fresh providers in registration order. Sources returns a snapshot. |
| DefaultConfigurationRoot | Constructor `(providers: Sequence<ConfigurationProvider>)` copies and owns registrations. Later providers win, including Some(null). Providers returns a snapshot of references. Reload calls each Load. Dispose is idempotent; existing sections share its lifetime. |
| DefaultConfigurationSection | Constructor `(root: DefaultConfigurationRoot, path: string)`; Key is the final segment, Path is the full path, Value/indexer delegate to the root. Child sections are live. |
| MemoryConfigurationSource | Constructor `(initialData: Sequence<ConfigurationEntry>)` snapshots entries. Build creates a new MemoryConfigurationProvider. |
| MemoryConfigurationProvider | Constructor with initialData; copies key/value data. Find/Set use ordinal-ignore-case keys; repeated keys replace earlier values. Load does nothing, preserving in-memory mutations. GetChildKeys returns sorted distinct immediate keys. |
| MemoryConfigurationExtensions | `ConfigurationBuilder.AddInMemoryCollection(initialData)` snapshots input and appends a source; returns the builder. |
| ConfigurationExtensions | `Configuration.GetConnectionString(name): string?` reads `ConnectionStrings:name`. |
| ConfigurationSectionExtensions | Exists() means non-null Value or at least one child. Empty strings exist; a null-only leaf does not. |
| ConfigurationServices | `ServiceCollection.AddConfiguration(configuration): Result<unit, InvalidServiceRegistrationError>` preserves an existing Configuration registration. The supplied instance remains caller-owned. |

Paths use `:`. Child keys that parse as Int32 after trimming sort numerically before text.
Distinct spellings of the same number, such as `1` and `01`, retain encounter order
within a provider and across providers in registration order. Text sorts using
ordinal-ignore-case comparison. Duplicate names retain their first spelling. Values and children
are independent. Child sequences are snapshots, while sections reflect current
values after writes or reloads. Key comparison follows runtime OrdinalIgnoreCase;
Unicode normalization is not applied. No concurrent access is supported.

The [integrated sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md)
registers a caller-owned configuration root, reads its localization directory at
startup and injects Configuration into GreetingService to select the greeting name.
Dispose the container before its borrowed configuration root.

Change tokens, command-line configuration providers,
binding and options are not implemented. Load/Set/source faults propagate;
no rollback is promised. See [design and .NET comparison](https://github.com/marinasundstrom/neoCLR/blob/main/docs/configuration.md).


## Try it

Build configuration from appsettings.json, then read a colon-delimited key. The file is read during Build; `use` disposes the root.

Run from `samples/extensions`, containing this appsettings.json:

```json
{
  // Configuration accepts comments and trailing commas, like Microsoft's provider.
  "Greeting": { "Name": "Ada", },
  "Localization": { "Directory": "resources", },
}
```

```raven
module Examples.Extensions.Introductions.Configuration

import System.*
import Neo.Configuration.*

func Main() -> int {
    let builder: ConfigurationBuilder = DefaultConfigurationBuilder()
    _ = builder.AddJsonFile("appsettings.json")
    _ = builder.AddEnvironmentVariables("NEOCLR_")
    use configuration = builder.Build()
    Console.WriteLine(configuration["Greeting:Name"] ?? "world")
    return 0
}
```

[Complete sample project](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/ConfigurationIntro) · [Build and run instructions](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md#introductory-examples)

## JSON file configuration

Reference the optional `Neo.Configuration.Json` assembly. `AddJsonFile` is in
Neo.Configuration; provider/source/error types are in Neo.Configuration.Json.
The abstractions and base implementation do not reference System.Data.

| API | Members and behavior |
| --- | --- |
| JsonConfigurationExtensions | `builder.AddJsonFile(path: string, optional: bool = false, reloadOnChange: bool = false)` adds a file source. Returns the builder; no I/O until Build. Named arguments may skip optional. |
| JsonConfigurationSource | Constructor `(path: string, optional: bool = false, reloadOnChange: bool = false)`, read-only Path/Optional/ReloadOnChange and Build(builder) producing a fresh provider. |
| JsonConfigurationProvider | Constructor `(path: string, optional: bool = false, reloadOnChange: bool = false)`; Path/Optional/ReloadOnChange, Find, Set, GetChildKeys, Load and Dispose. Relative paths use the working directory. Set changes memory only. Load faults on failure; Reload through the root rereads the file. |
| JsonConfigurationProvider.LoadText | Returns `Result<unit, JsonConfigurationError \| JsonConfigurationDisposedError>`. Parses and replaces values atomically, without reading a file or starting a watcher. |
| JsonConfigurationProvider.TryLoad | Returns `Result<unit, JsonConfigurationFileError \| FileSystemWatcherError \| JsonConfigurationDisposedError>`. A watcher error can occur during opt-in setup. A missing optional file clears the values. |
| JsonConfigurationError | Document failures are `Json(error: JsonParseError)`, `InvalidRoot`, and `DuplicateKey(key: string)`. The last case identifies the colliding flattened key under case-insensitive comparison. |
| JsonConfigurationFileError | `File(error: FileReadError)` preserves the storage cause. `Document(error: JsonConfigurationError)` preserves the parse or flattening cause. |
| JsonConfigurationDisposedError | `Path` identifies the disposed provider on an explicit load. |

Objects use colon keys and arrays numeric segments. Strings decode JSON escapes;
numbers retain their text, booleans become True/False, null stays null, empty
objects yield null and empty arrays yield an empty string. The root must be an
object. The provider accepts line/block comments, trailing commas and an initial
UTF-8 BOM, using the public [JSON document options](json.html#document-parsing-options).
The default maximum nesting depth is **64**, as in .NET. There is no provider-specific
1 MiB cap; runtime allocation and Int32 file-size limits still apply. Depth/syntax
failures preserve prior values. Empty containers overwrite an earlier flattened key;
a scalar encountered after an existing key is a duplicate, matching .NET ordering.
The DOM still rejects identical JSON property names before flattening; repeated
objects with disjoint descendants are a remaining compatibility gap.
The sample's [appsettings.json](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/appsettings.json)
sets Greeting:Name and Localization:Directory.

## Automatic reload

Pass `reloadOnChange: true` to AddJsonFile or JsonConfigurationProvider/Source.
Both optional and reloadOnChange default to false. TryLoad/Load starts a watcher
on the parent directory, filtered to the file, before the initial read. The parent
must exist even for an optional file; watching rejects empty/wildcard filenames.
Changes, deletion, rename/replacement and rescan notifications schedule a read after
250 ms without another notification. Callbacks run on the runtime owner thread;
the application must keep its asynchronous event loop alive.

Existing sections and DI consumers read the new values without rebuilding services.
`LastReloadError: Optional<JsonConfigurationFileError>` records the most recent
background file or document failure. Successful background loading clears it. Malformed JSON or a
missing required file leaves the last valid values intact. Deleting an optional
file clears its values. Initial Load still faults; use TryLoad for recoverable setup.
LoadText does not start watching. Set changes memory only and does not stop watching.

Dispose stops the timer and watcher permanently and is idempotent. Retained provider
values remain readable/mutable, but TryLoad and LoadText return `JsonConfigurationDisposedError`. Disposing
the owning configuration root disposes its providers and invalidates its sections.
No reload token or application callback API is introduced in this slice.

The integrated sample's `--watch` mode observes edits for 30 seconds. The localization
directory is read at startup; changing it does not rebuild the localization service.
The added parameter changes assembly signatures: rebuild callers against the matching
compiler and libraries. Existing source calls remain valid through parameter defaults.


## Environment variables

Reference `Neo.Configuration.EnvironmentVariables`; import `Neo.Configuration.*`
for registration and `Neo.Configuration.EnvironmentVariables.*` for provider types.
Add JSON first, then environment variables to allow deployment settings to override
file values. Registration alone does not read the environment.

| API | Members and behavior |
| --- | --- |
| EnvironmentVariablesExtensions | `ConfigurationBuilder.AddEnvironmentVariables(prefix: string? = null): ConfigurationBuilder` appends a source. Null and empty prefixes include all variables. |
| EnvironmentVariablesConfigurationSource | Constructor `(prefix: string? = null)`, read-only `Prefix`, and `Build(builder)` creating an independently owned provider. |
| EnvironmentVariablesConfigurationProvider | Constructor `(prefix: string? = null)`; `Load()` atomically replaces its snapshot; `Find(key): Optional<string?>`, `Set(key, value)` and `GetChildKeys(parentPath)` follow the base provider contract. Set changes memory only; reload discards local writes. |

Keys ignore case. `__` becomes `:` in both variable names and the prefix, and the
matched prefix is removed. Numeric segments represent array indices; single
underscores, dots and hyphens remain literal. Values remain unmodified strings,
including empty strings, newlines and equals signs. For example,
`NEOCLR_Logging__LogLevel__Microsoft.Hosting.Lifetime=Warning`, with prefix
`NEOCLR_`, supplies `Logging:LogLevel:Microsoft.Hosting.Lifetime`.
`NEOCLR_Greeting__Name=Ada` overrides the introductory sample's JSON greeting.
Later providers win; environment variables are not automatically registered.

.NET 10 connection-string aliases are recognized before prefix filtering:
MYSQLCONNSTR_, SQLAZURECONNSTR_, SQLCONNSTR_, POSTGRESQLCONNSTR_, CUSTOMCONNSTR_,
APIHUBCONNSTR_, DOCDBCONNSTR_, EVENTHUBCONNSTR_, NOTIFICATIONHUBCONNSTR_,
REDISCACHECONNSTR_ and SERVICEBUSCONNSTR_ map to `ConnectionStrings:<suffix>`.
MySQL adds `<key>_ProviderName=MySql.Data.MySqlClient`, SQL/SQLAzure use
`System.Data.SqlClient`, and PostgreSQL uses `Npgsql`; other aliases add no metadata.
Normalized collisions use the last enumerated value; OS enumeration order is not
specified. Snapshot failure or invalid host Unicode terminates loading. No polling,
notifications, process-environment mutation or user/machine environment targets are
provided. See [design and .NET comparison](https://github.com/marinasundstrom/neoCLR/blob/main/docs/configuration.md).

## Reload subscriptions (development, 2026-11-13)

Configuration now inherits `ConfigurationReloadSource`, with
`SubscribeReload(callback: () -> unit) -> Disposable`. Sections delegate to their
root and observe changes anywhere in it. ConfigurationRoot.Reload loads every
provider before notifying once, even when values are unchanged. Set does not
notify. Providers can optionally implement ConfigurationReloadSource to announce
successful independent reloads; JsonConfigurationProvider does so after successful
TryLoad/LoadText (including watcher reload and optional deletion), never after a
failed parse/read. Roots forward these notifications and coalesce those received
during explicit Reload. Root/provider disposal detaches registrations.

`ConfigurationReloadSignal` is the reusable implementation: SubscribeReload returns
an idempotently disposable handle, Notify invokes a snapshot in registration order,
and Dispose clears callbacks and disallows new subscriptions. Registrations added
during notification wait for the next one; disposed registrations are skipped.
Callbacks run synchronously on the owner thread, faults propagate, and reentrant
reload is unsupported. Disposing a subscriber handle releases the callback.

This minimal recurring subscription follows .NET's reload-to-logging behavior
without implementing IChangeToken, OptionsMonitor or general rebinding. Custom
Configuration implementations must implement the new subscription contract;
non-reloading providers need no new API. Neo.Logging.Configuration owns its
registration through the factory, so cached loggers update automatically.

## TOML file configuration (development after Preview 20)

`builder.AddTomlFile(path, optional: false)` registers a file for the next Build
and each explicit root Reload. Optional suppresses a missing file. Each root gets
its own provider. Read-only document parsing comes from [System.Data.Toml](toml.md).

Tables contribute colon-separated paths and arrays contribute zero-based numeric
segments. Booleans become `True` or `False`, integers are decimal, and temporal
values retain their TOML spelling. Empty tables contribute a present null and
empty arrays contribute an empty string. Projected keys use configuration's
case-insensitive comparison. A collision reports the flattened key.

`TomlConfigurationProvider.LoadText` reports a `TomlParseError` or a
`TomlDuplicateKeyError`. `TryLoad` can also return the original `FileReadError`.
Either operation keeps the last successful snapshot when a load fails. This
provider supports explicit reload. Automatic file watching remains available
through the JSON provider.

Neo.Web loads optional `appsettings.toml`, optional
`appsettings.{Environment}.toml`, then environment variables. To migrate an app
that keeps JSON settings, register them before Build:

```raven
use builder = WebApplication.CreateBuilder()
_ = builder.Configuration.AddJsonFile("appsettings.json")
use app = builder.Build()!
```

Later registrations override earlier providers. In this example, explicit JSON
can override the builder defaults.
