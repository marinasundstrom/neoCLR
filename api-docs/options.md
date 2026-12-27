# Typed options

<a id="typed-options-development"></a>

Use `Options<T>` for a setting that should stay fixed after its first read,
`OptionsSnapshot<T>` for a consistent value during a request or command, and
`OptionsMonitor<T>` for a long-lived service that should pick up changes.
[Browse the Neo.Options types](api/Neo/Options/index.html).

## Read a greeting before and after reload

In OptionsIntro, `options.json` supplies `App:Greeting = "Hello from options"`
and `App:Repeat = 2`. The app binds those settings, then a configuration callback
sets `Repeat` to `3`. Its greeting service reads the monitor’s `CurrentValue`
each time it describes the greeting.

The sample reads the default and scoped values, changes `App:Greeting` to
`"Updated"` in memory, and calls `configuration.Reload()`. Here is what each
reader sees for the default options name:

| Reader | Before reload | After reload |
| --- | --- | --- |
| `Options<AppSettings>.Value.Greeting` | `Hello from options` | `Hello from options` |
| `OptionsSnapshot<AppSettings>.Value.Greeting` in the original scope | `Hello from options` | `Hello from options` |
| `OptionsMonitor<AppSettings>.CurrentValue.Greeting` | `Hello from options` | `Updated` |
| Snapshot first read in a new scope after reload | — | `Updated` |

The first read matters. A snapshot caches each name on demand. A scope opened
before reload can still see the updated value for a name it first reads afterwards.
The monitor replaces its cached object; a caller holding the previous object
continues to see its original fields.

Run the sample from `samples/extensions` so it can find `options.json`. With
the checked-in settings and no environment overrides, it prints:

```text
Initial: Hello from options (3)
Reloaded: Updated
Current: Updated (3)
Cached: Hello from options
Existing scope: Hello from options
New scope: Updated
```

`Reloaded` is printed by the monitor’s change listener. `Repeat` stays at
three because the app’s callback also runs when binding the replacement.
[Build and run OptionsIntro](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md#typed-options-introduction)

## Registration and binding

Register a fresh reference-type settings factory with
`services.AddOptions<T>(create, name = "")`. The default name is the empty
string. Other names compare ordinally and case-sensitively. Registration returns
`Result<OptionsBuilder<T>, InvalidServiceRegistrationError>` and preserves the
first default factory. The builder exposes its `Services` and `Name`.

In the sample, `BindConfiguration("App", bind)` reads the section from the
configuration root registered in DI. The delegate chooses how to read, convert
and validate each field. The next step, `Configure(configure)`, applies the
application’s override. Steps run in registration order. `Configure` applies
to the builder’s name and `ConfigureAll` applies to every name.
[Greeting registration and binding](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/src/OptionsIntro/Examples/Extensions/Introductions/Options/GreetingServiceCollectionExtensions.rvn)

Standalone applications call `AddConfiguration` before building the provider.
Neo.Web registers its configuration root during Build. Configuration resolution
is deferred until the options are resolved. An empty section path selects the root.
To bind an existing section directly, use `Bind(configuration, bind)`. Both
binding methods return registration results. Bind once per source and name to
avoid duplicate notifications.

## Reload and ownership

Resolve `Options<T>` and `OptionsMonitor<T>` from the root provider or a scope.
Resolve `OptionsSnapshot<T>` from a scope; a root lookup reports a
`ScopeRequired` resolution error. To create a fresh object on every call, use
`OptionsFactory<T>.Create(name)`.

A configuration write alone does not notify the monitor. Call `Reload()` or use
a configuration provider with automatic reload enabled. For the affected name,
the monitor constructs and caches a fresh value before invoking listeners in
registration order. Other names keep their cached values.

Keep the disposable returned by `OnChange` for as long as the consumer needs
notifications. A listener added during notification starts on the next change;
a disposed listener is skipped. Callbacks run on the owner queue and must avoid
recursive reload or resolution of the same options.

DI disposes the monitors it creates and detaches their subscriptions. Keep the
configuration root alive until the provider is disposed. Treat returned settings
as read-only: the options wrappers do not clone or dispose the settings object.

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

<a id="net-baseline-and-current-gaps"></a>

## Binding limits

`Neo.Options` supports reference-type settings, explicit factories and typed
binding delegates. Applications supply their own validation in the binding or
configuration step. Automatic property binding, startup validation and a
recoverable options validation pipeline are unavailable. A binding callback
failure is terminal. [Design and .NET comparison](https://github.com/marinasundstrom/neoCLR/blob/main/docs/design/options-foundation.md)
