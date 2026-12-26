# Typed options (development)

Neo.Options provides the .NET-style settings lifetimes below. It is an optional
extension, with contracts in Neo.Options.Abstractions, implementation/DI registration
in Neo.Options, and binding/reload integration in Neo.Options.Configuration.
[Browse types and members](api/Neo/Options/index.html).

| View | DI lifetime | Value behavior |
| --- | --- | --- |
| `Options<T>.Value` | Singleton | Default value, created and cached on first access |
| `OptionsSnapshot<T>.Value/Get(name)` | Scoped | Independent lazy cache for each name in each scope |
| `OptionsMonitor<T>.CurrentValue/Get(name)` | Singleton | Named cache replaced on source reload |
| `OptionsFactory<T>.Create(name)` | Transient | Fresh object followed by ordered configuration |

The default name is `""`. Names compare ordinally and case-sensitively. Resolution of
Snapshot from the root provider returns `RequiredServiceError.Resolution(ServiceResolutionError.ScopeRequired(type))`. Existing scopes
and singleton Options retain their cached values after reload; a new scope sees
current configuration. Consumers should treat published settings as read-only.
Objects are not cloned, deeply immutable, or disposed by their options wrappers.

## Registration and binding

`ServiceCollection.AddOptions<T>(create, name = "")` returns
`Result<OptionsBuilder<T>, InvalidServiceRegistrationError>`. Supply a fresh reference-type instance
factory. Existing registrations are preserved; the first default factory wins.
`OptionsBuilder.Services` and `Name` expose the registration target. `Configure`
adds a step for that name; `ConfigureAll` adds a step for every name. Both return
`Result<unit, InvalidServiceRegistrationError>`. Steps execute in registration order.

`OptionsBuilder<T>.Bind(configuration, bind)` adds a configuration step and recurring
reload source for the builder's name, returning `Result<unit, InvalidServiceRegistrationError>`.
The explicit typed delegate reads keys and chooses conversion/default/error policy.
No automatic reflection binder or constructor activation is implied. Bind once per
configuration source/name to avoid duplicate notifications. The supplied section or
root must outlive the provider; the adapter never disposes it.

The tested [OptionsIntro sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/OptionsIntro)
encapsulates feature registration in a ServiceCollection extension. The composition
root registers configuration once and supplies only a configuration lambda to the feature:

```raven
let services: ServiceCollection = DefaultServiceCollection()
_ = services.AddGreeting(options => {
    options.Repeat = 3
})!
_ = services.AddConfiguration(configuration)!
use provider = services.Build()!
let greeting = provider.GetRequiredService<GreetingService>()!
```

The extension registers both options and their consumer. DI supplies the monitor
through GreetingService's constructor; the service does not read configuration or
locate its own dependencies:

```raven
internal extension GreetingServiceCollectionExtensions for ServiceCollection {
    func AddGreeting(configure: (AppSettings) -> Void) -> Result<unit, InvalidServiceRegistrationError> {
        let options = self.AddOptions<AppSettings>(() => AppSettings())?
        _ = options.BindConfiguration("App", (section, value) => {
            value.Greeting = section["Greeting"] ?? "Hello"
            let repeat = Int32.Parse(section["Repeat"] ?? "1")!
            value.Repeat = repeat
            if value.Repeat < 1 { Panic("App:Repeat must be positive") }
        })?
        _ = options.Configure(configure)?
        return self.AddSingleton<GreetingService>(provider => {
            let options = provider.GetRequiredService<OptionsMonitor<AppSettings>>()?
            return Ok(GreetingService(options))
        })
    }
}
```

The lambda runs after binding on every fresh options instance. Here the code setting
`Repeat = 3` overrides both JSON's `2` and the sample validation's environment value
`7`, including after reload. Each Configure step applies in registration order.
Feature registration can expose this callback without adding a new options mechanism.

`BindConfiguration(sectionPath, bind)` resolves the Configuration registered in DI.
Empty path selects the root. Resolution is deferred until options are resolved;
missing configuration or invalid lifetimes propagate their dependency lookup error as the factory cause through
DI resolution. Binding remains typed and explicit. The adapter subscribes to the
selected section's recurring reload source and preserves the builder's options name.
Configuration registration may come after feature registration. Neo.Web already
registers its root during Build, so feature extensions do not receive Configuration
as a parameter or build an intermediate service provider. Standalone applications
call AddConfiguration once, as above. Configuration ownership remains with the host.
This follows [.NET's BindConfiguration contract](https://learn.microsoft.com/en-us/dotnet/api/microsoft.extensions.dependencyinjection.optionsbuilderconfigurationextensions.bindconfiguration).

## Reload and ownership

`OptionsMonitor.OnChange((value, name) => ...)` returns a Disposable registration.
A source notification constructs a fresh value, replaces that name's cache, then
notifies listeners in registration order. Other names keep their cached instances.
Previously returned objects are not mutated. A listener added during notification
starts on the next notification; a disposed listener is skipped. Setting a
Configuration value alone does not invalidate options: call Reload, or use a
provider's supported automatic reload. All access/callbacks run on the owner queue;
this foundation makes no cross-thread synchronization guarantee.

DI owns created monitors. Dispose detaches sources/listeners, releases caches and
factory captures, and is idempotent. Monitor access after disposal faults.
Configuration, callbacks' other resources and settings remain caller-owned.
Configuration callback failures propagate as terminal failures; no recoverable
options validation pipeline is provided in this slice. Callbacks must not recursively
resolve the same options or recursively trigger their own reload.

## Direct construction and extension contracts

- `OptionsValue<T>(value)` wraps a caller-supplied constant without cloning it.
- `DefaultOptionsFactory<T>(create, steps)` copies the step sequence and applies it
  after each creation. `NamedConfigureOptions<T>(name, action)` selects one name;
  a null name applies to all names.
- `DefaultOptionsManager<T>(factory)` provides an independent named cache and
  implements Snapshot; DI creates separate managers for Options and Snapshot.
- `DefaultOptionsMonitor<T>(factory, sources)` subscribes to each source at construction.
- `ConfigureOptions<T>.Configure(name, options)` is the ordered extension point.
- `OptionsChangeSource<T>.Name/Subscribe(callback)` supplies recurring named invalidation;
  the monitor owns returned handles, not the source.
- `ConfigurationOptionsChangeSource<T>(configuration, name = "")` adapts SubscribeReload.

## .NET baseline and current gaps

Lifetimes, names and instance replacement follow Microsoft.Extensions.Options.
Explicit factories and binding delegates avoid native reflection requirements at the
cost of application code. Validation/post-configuration/startup validation, automatic
binding and public cache controls are not implemented. Construction and registration
remain immediate operations; they do not need asynchronous names or Tasks.

Implementations/builders constrain T to class. The qualified native bridge currently
rejects constrained generic interface declarations, so interface declarations lack
that constraint; reference-type settings remain the supported contract. This is a
provisional metadata gap, not intended value-type support. See the
[research and tradeoffs](https://github.com/marinasundstrom/neoCLR/blob/main/docs/design/options-foundation.md) in the repository and
[qualification](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/options-20261114/README.md).
