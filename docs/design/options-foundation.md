# Neo.Options foundation — development contract

Author direction, 2026-11-14: after the asynchronous append foundation, implement
Neo.Options fundamentals similar to Microsoft.Extensions.Options, including
Configuration and DI support, and add a sample. The asynchronous file logger also
remains explicitly requested. This note records the bounded implementation and its tradeoffs.
Qualification is recorded separately; no complete .NET parity is claimed.

## Minimal contracts

Follow .NET's three views: a singleton default value cached at first access,
a scoped snapshot cached separately per name, and a singleton monitor invalidated
by configuration reload. Use neoCLR interface names without I: Options<T>,
OptionsSnapshot<T>, OptionsMonitor<T>. Default name is the empty string; named
options compare ordinally and case-sensitively. Construction/configuration runs
synchronously on the owner queue; these are in-memory operations, not asynchronous
I/O disguised by a task result.

Use closed-generic DI registrations and an explicit fresh-instance factory. The
builder will collect ordered configuration actions; a configuration adapter
accepts a typed binding delegate and subscribe the monitor to the supplied section's
reload source. This reuses current Configuration notification/ownership contracts
and avoids making generic reflection construction/property binding prerequisites.
The constructor and binding delegate are deliberate initial differences from .NET's
Activator/ConfigurationBinder convenience surface: they work with native trimming
and make conversion policy explicit, at the cost of more application code. Automatic
binding remains a documented coverage gap, not a permanent prohibition.

Preserve externally supplied configuration ownership. The container owns created
monitor subscriptions, and listener registrations are independently disposable.
Reload replaces option instances instead of mutating objects already handed to
consumers; previously observed values and existing scoped snapshots remain stable.
Configuration actions may be supplied by application code, so consumers should treat
published options as read-only. Do not infer deep immutability from the wrapper.

The first consumer loads JSON and environment overrides, registers typed options,
resolves them through DI, and demonstrates the difference between a cached value,
a snapshot and reload-aware monitoring. Validation and startup validation are
separate pipeline capabilities to scope explicitly; no complete .NET parity is claimed.

## Primary-source comparison

- [.NET 10 service registration](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Options/src/OptionsServiceCollectionExtensions.cs)
  establishes singleton Options/Monitor, scoped Snapshot and transient Factory.
- [.NET 10 factory](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Options/src/OptionsFactory.cs)
  creates an instance, applies configuration and post-configuration in order, then
  validates. Neo's first slice needs ordered configuration and fresh instances;
  additional phases must retain that ordering when introduced.
- [.NET 10 manager](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Options/src/OptionsManager.cs)
  caches by name. The singleton default view and scoped snapshot must have separate
  caches, even when they share an options factory implementation.
- [.NET 10 monitor](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Options/src/OptionsMonitor.cs)
  removes a changed name, recreates it and notifies listeners. Neo reuses recurring
  ConfigurationReloadSource notifications instead of introducing change-token APIs.
- [Microsoft options guide](https://learn.microsoft.com/en-us/dotnet/core/extensions/options)
  supplies the application-facing baseline and records the larger validation,
  binding and hosting feature set outside a minimal foundation.

## Qualification

The focused consumer covers registration preservation and configure ordering, named
isolation, lazy caches, DI singleton/scoped lifetimes, root-scope rejection, reload
replacement and listener ordering/disposal in interpreter/JIT/native. OptionsIntro
loads JSON/environment settings and uses DI. See [evidence](../validation/options-20261114/README.md).
The API reference is rendered from the matching assemblies.

The qualified native compiler rejects constrained generic interface declarations;
interfaces omit that syntax while concrete implementations/builders enforce class
settings. A same-name nongeneric helper also confused generic imports, so that
nonessential facade is omitted in favor of OptionsValue. These remain compiler gaps,
not alternative platform semantics. Registration/configuration/monitor callbacks
remain owner-thread operations, with terminal callback failures and no validation
Result pipeline yet. There is no new synchronization contract or automatic logging
rewiring through Options in this slice.

## Configuration resolved through DI

Author clarification: frameworks make Configuration available without passing it
through feature-registration parameters. BindConfiguration(sectionPath, bind) now
registers a transient named configuration step and a singleton reload source that
resolve Configuration only during service resolution. This permits host registration
at Build and avoids constructing an intermediate provider. Empty path binds the root;
a missing configuration dependency propagates as a service factory cause. The application/host
continues owning the root. The source baseline is [.NET 10 BindConfiguration](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Options.ConfigurationExtensions/src/OptionsBuilderConfigurationExtensions.cs).
Neo retains the explicit typed binding delegate instead of reflection binding.
The sample's AddGreeting callback remains ordered after binding and reapplied on reload.
