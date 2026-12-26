# Neo.Configuration foundation (development)

The author requested Microsoft.Extensions.Configuration as the baseline, separate
abstractions and integration into the existing DI sample (2026-10-29).

`Neo.Configuration.Abstractions` references only System.Runtime. Its contracts
are Configuration, ConfigurationSection, ConfigurationRoot, ConfigurationBuilder,
ConfigurationSource and ConfigurationProvider, plus immutable ConfigurationEntry
inputs and provider-neutral helpers. `Neo.Configuration` adds default root/section/
builder implementations, an in-memory source/provider and DI registration. It
references its abstractions and Neo.DependencyInjection.Abstractions, not the DI
container. The optional `Neo.Configuration.Json` project adds file configuration through
public System.Data.Json APIs without a friend-assembly grant. All three projects
share the component's `src` folder; its Raven tests live
under `test/Neo.Configuration.Tests`.

## Baseline and decisions

The implementation follows .NET 10's
[configuration root](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Configuration/src/ConfigurationRoot.cs),
[sections](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Configuration/src/ConfigurationSection.cs)
and [provider model](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Configuration/src/ConfigurationProvider.cs).
Later providers override earlier ones; explicitly present null masks lower values.
Colon paths represent hierarchy, including nodes with both values and children.
Sections are live views and never null. Writes reach all providers and do not imply
persistence. In-memory Reload preserves changes; custom providers choose how Load
refreshes data. Immediate children are distinct ignoring case and sort numeric
Int32 segments before text. Empty path segments remain representable.

Raven interfaces omit the I prefix, so concrete implementations use Default names.
Provider Find returns Optional<string?> instead of bool/out: None is absent and
Some(null) is present. GetChildKeys takes only the parent path; the root owns merge,
deduplication and ordering instead of asking providers to merge earlier keys. This
reduces provider obligations but is not a signature-compatible .NET port.
Builder Sources is an inspection snapshot rather than .NET's mutable IList; Add
is the supported mutation path in this slice. ConfigurationRoot explicitly extends Disposable so callers can express lifetime
through the abstraction. AddConfiguration preserves an existing Configuration
registration and borrows the supplied instance; the caller disposes its root after
the container. The root owns each provider registration, including duplicates.

Case-insensitive operations use the runtime's OrdinalIgnoreCase contract, including
its documented Unicode simple-fold behavior; they do not normalize Unicode.
Colon scanning uses actual UTF-8 boundaries even when case-equivalent parent names
have different byte lengths. The internal substring helper temporarily uses the
runtime's obsolete SliceUtf8 API; replace it when the public unbounded decoding/view
replacement is available. This is implementation debt, not a new string contract.
The initial memory provider uses linear lookup and copied entry sequences. No
performance improvement or concurrency guarantee is claimed.

## Scope and gaps

Access is synchronous and owner-thread serialized. Source Build and provider Load/
Set failures propagate using the runtime's terminal fault behavior; transactional
reload, rollback and recoverable provider-load errors are not implemented. Writes
with no providers and reads/writes/reloads through a disposed default root fault.
No IChangeToken equivalent or GetReloadToken is supplied yet.
Command-line providers, binder, options, mutable configuration
manager, debug views and builder Properties are gaps, not claimed replacements.
The sample reads configuration from appsettings.json and uses JSON localization
resources. No artifact-folder change or automatic logging configuration
binding is included.

See the [API reference](../api-docs/configuration.md),
[integrated sample](../samples/extensions/README.md) and
[focused qualification](validation/neo-configuration-20261029/README.md).

## appsettings.json provider

The author additionally requested appsettings.json loading. The optional
Neo.Configuration.Json assembly provides JsonConfigurationProvider/Source and
AddJsonFile. Required files are the default; optional ignores only NotFound. Paths
are explicit and relative paths resolve against the current working directory.
No automatic directory search or environment suffix selection occurs. Watching is opt-in.

Objects flatten through colon paths and arrays through zero-based numeric segments.
The root must be an object. Scalars become strings; number spelling is retained,
booleans use True/False, null stays null, empty objects become null and empty arrays
become empty strings, following the [.NET 10 JSON configuration parser](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Configuration.Json/src/JsonConfigurationFileParser.cs).
Scalar flattened collisions are rejected. Empty containers overwrite prior values,
matching Microsoft.Extensions.Configuration.Json ordering. JsonConfigurationError preserves
the parser cause and distinguishes InvalidRoot and DuplicateKey. File loads preserve
that document error or the underlying FileReadError in JsonConfigurationFileError.
Explicit loads can also report a disposed provider. TryLoad exposes the original
FileSystemWatcherError if automatic watcher setup fails. TryLoad and
LoadText return Results and replace data only on success; Load faults on failure.
An optional missing-file reload clears prior data. Root reload is not transactional
across providers. Writes modify only provider memory; reloading restores file values.

The provider uses the public JSON document parser with
`JsonDocumentOptions.CommentHandling = JsonCommentHandling.Skip` and
`AllowTrailingCommas = true`, matching
[Microsoft's configuration JSON parser](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Configuration.Json/src/JsonConfigurationFileParser.cs).
Line and block comments and single trailing commas in objects/arrays are accepted;
quoted comment markers remain text. An initial UTF-8 BOM is stripped. The default
maximum container depth is 64. There is no 32-value or 31-entry restriction.

Development 2026-11-13 removes the configuration-specific 1 MiB cap. File reads use
the platform's Int32 maximum; text inputs have no separate provider byte cap.
Runtime allocation budgets still apply. Parsing and flattened storage are fully
buffered, and ordinal duplicate detection/flat-key storage currently use linear
searches. Very large configurations may need storage optimization.

## Opt-in file reload and native defaults (2026-10-30)

`AddJsonFile(path, optional: bool = false, reloadOnChange: bool = false)` follows
[Microsoft's JSON registration defaults](https://source.dot.net/Microsoft.Extensions.Configuration.Json/JsonConfigurationExtensions.cs.html).
The provider watches the containing directory so editor atomic replacement also
reloads. It debounces all matching notifications with a 250 ms one-shot timer,
matching the default delay in
[FileConfigurationSource](https://source.dot.net/Microsoft.Extensions.Configuration.FileExtensions/FileConfigurationSource.cs.html).
Setup uses public System.IO.FileSystemWatcher and System.Concurrency.Timer APIs;
notifications and reads are serialized on the runtime owner thread. Windows and
macOS use their existing watcher backends. Preview 19 qualification now covers
Windows watcher ownership/lifecycle; Windows reload additionally needs the newly
implemented [native file-input binding](windows-native-host.md#bounded-utf-8-file-input-2026-10-30-development).
The refreshed Windows package remains under qualification.

On December 26 the default FSEvents backend passed all six native provider
tests on a clean macOS 26.7.3 ARM64 runner. The interpreter and JIT each passed
the seven-phase configuration fixture with ordinary writes, malformed JSON,
atomic replacement, required deletion, optional creation and deletion, and
disposal. The test read through an existing DI section and logger and checked
that the default unwatched configuration retained its original value. The runner
built the runtime and code generator from source and used the Preview 20 JIT
host with the updated configuration and test assemblies.
[Qualification log](https://github.com/marinasundstrom/neoCLR/actions/runs/51875614121).

On the macOS 27.0.1 development host, a standalone Apple FSEvents client
reproduced the missed writes. Both host and per-device streams reported a
successful start. A stream opened at a recorded event ID delivered the
history-complete marker, but no matching live event arrived during 40 seconds
of writes. The native provider also missed creates. This isolates the observed
failure to host event delivery; the underlying OS cause is unknown.

To distinguish a host delivery problem from a configuration failure, first run
`cargo test -p neoclr-filewatch-provider native_watch_reports_changes_and_releases_handles`.
Then run `scripts/validate-configuration-reload.py` with a matching bundle.
The validator reports the last ready phase on timeout. On a slow JIT host,
`--startup-timeout SECONDS` extends the wait before the first ready phase
while preserving the deadline for each subsequent file change.

Background failures retain the last valid data and are exposed by LastReloadError;
optional deletion instead clears data. This deliberately avoids an unobserved
background terminal fault: callers can inspect a typed error and recovery clears it.
It differs from .NET's OnLoadException policy surface and does not yet provide
the full change-token API. Minimal recurring reload subscriptions are available
as described below. Each root owns independent watchers; disposal closes them. The DI
registration still borrows the root. Live sections and injected Configuration read
current values; already constructed settings/services are not automatically rebound.

The native compiler now emits/imports scalar and reference-null parameter defaults
in native metadata. Omitted arguments are inserted at the call site; runtime arity
is unchanged. This consolidates JSON provider/source/registration overloads. Rebuild
binary consumers. Nominal value defaults, including CancellationToken = default, are now supported
by the matching compiler/runtime bundle; consumers must rebuild.
See [default-argument contract and validation](parameter-defaults.md).


## Environment-provider foundation (2026-11-13)

Author-directed scope: mirror Microsoft.Extensions.Configuration's JSON and
environment-variable foundations and key conventions, with breaking changes allowed;
not the entire ASP.NET Core host configuration stack. Baselines are the
[configuration key conventions](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/configuration/?view=aspnetcore-10.0#configuration-keys-and-values)
and shipped [.NET 10 environment provider](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Configuration.EnvironmentVariables/src/EnvironmentVariablesConfigurationProvider.cs).
The optional `Neo.Configuration.EnvironmentVariables` assembly depends on Runtime,
abstractions and the base configuration implementation, not JSON or System.Data.
See the [type/member contract](../api-docs/configuration.md#environment-variables).

Keys ignore case, use colons for hierarchy and numeric child segments for arrays.
Environment `__` normalization and prefix filtering/removal compose with those
contracts. Dots, single underscores and hyphens are literal; JSON property names do
not acquire environment-only normalization. Later registered providers override
earlier ones, including empty values. Connection-string aliases and provider names
follow the shipped .NET 10 table. Normalized collisions retain the last enumerated
entry without promising OS enumeration order. Set mutates only the snapshot;
explicit Reload rereads the environment and removes local-only entries.

`System.Environment.GetEnvironmentVariables` supplies the reusable process snapshot.
The runtime-owned OS adapter is appropriate here: it extends the existing process
environment service and requires consistent interpreter/native text ownership;
a separately packaged FFI dependency adds no independently deployable service.
A private InternalCall transports owned UTF-8 `name=value\0` records; managed code
projects them into a map. Unix enumeration uses ordinal keys; Windows uses
ordinal-ignore-case keys and excludes drive-directory pseudo variables. The C buffer
is freed after copying into managed text. Native allocation registers roots before
publication and obeys existing text/heap budgets. Invalid host Unicode is terminal,
an explicit cost of neoCLR's UTF-8 text contract. Concurrent external environment
mutation is unsupported. No new compiler metadata encoding or Runtime Contract
configuration is introduced; JIT/AOT use the existing environment binding group
with an exact new zero-argument InternalCall and matching helper symbols.

JSON retains the existing default depth of 64, comment/trailing-comma support,
null/empty representations, flattened keys and explicit provider ordering. Its
1 MiB cap is removed, and empty-container overwrites now match .NET. Remaining
foundation gaps are recorded explicitly: the DOM rejects repeated identical JSON
property names even when .NET can flatten disjoint descendants; file paths remain
working-directory-relative rather than IFileProvider/base-path based; only UTF-8
file decoding is supported; failed background reload preserves the previous values
rather than reproducing Microsoft's complete file-provider error policy.
No new binder/options/change-token/file-provider surfaces are introduced.

[Focused validation](validation/configuration-environment-20261113/README.md)
covers the key conventions and real process-variable loading across execution modes.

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
