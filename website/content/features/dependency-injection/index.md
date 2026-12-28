# Dependency injection: explicit ownership and lifetimes

A command needs a `Greeter`, and the greeter needs `GreetingSettings`.
Register the settings once and let the service provider supply them to the
greeter’s constructor. A scope gives the greeter a lifetime bounded by the
command.

<a id="try-it"></a>

## A greeting command with a scoped service

The sample registers a settings instance containing the prefix `Hello`, builds
the provider and resolves the greeter from a new scope:

```raven
{{DI_GREETING_SAMPLE}}
```

`CreateGreeting("Ada")` returns `Ok("Hello, Ada!")`. The caller supplies
only the name. The provider chooses the registered settings when it constructs
the greeter, and `use` disposes the scope and root when the command returns.
[Run the greeting command](https://github.com/marinasundstrom/neoCLR/tree/main/docs/experiments/dependency-injection/sample)

## A scope owns its services

| Lifetime | When a consumer gets the same instance |
| --- | --- |
| Transient | Each resolution creates a new instance. |
| Scoped | Resolutions within the same scope share one instance. A second command can open its own scope. |
| Singleton | All scopes of one root provider share the instance. |

Dispose scopes explicitly. The container releases disposable services it creates
in reverse creation order. An instance passed directly to `AddSingleton`, as
with the settings above, stays caller-owned. A singleton cannot capture a scoped
service from the root provider. [Registering an existing instance](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/DependencyInjectionIntro)

## Lookups distinguish absence from failure

Use `GetRequiredService<T>()` for a dependency the application needs to run.
For an optional dependency, `GetService<T>()` returns `None` if it has no
registration. A factory that fails still returns an error, including its cause.
The greeting command uses `?` so a registration, build, scope or lookup failure
reaches its caller.

For multiple registrations of the same type, a single lookup selects the last
matching registration. `GetServices<T>()` returns all matches in registration
order. Building the provider snapshots the registrations and prepares constructor
plans; it creates the greeter on resolution. [Resolution errors and constructor selection](/docs/dependency-injection.html)

## Register a function by key

When two implementations share the same type, give each a key. For example,
the function-service test registers two functions of type `(int) -> int` under
`"increment"` and `"double"`. A consumer resolves
`GetRequiredKeyedService<(int) -> int>("double")` and calls the returned
function. A lookup with an unknown key cannot use the unkeyed registration.
[Keyed services](/docs/dependency-injection.html)

## Supply defaults without replacing application choices

Use a `TryAdd` registration for a library default so the application can
supply its own service. The result is `Ok(true)` if added and `Ok(false)` when the
service type and key already have a registration. The check does not invoke
a factory. [Registration API](/docs/api/Neo/DependencyInjection/ServiceCollection/method_TryAdd.html)

<a id="current-boundaries"></a>

## Native constructor activation

A native build needs constructor metadata for services the provider constructs.
The greeting project includes its retention settings beside the project file.
For an open generic mapping, retain the closed shapes that the application
resolves. Each closed type has its own scoped or singleton instance.
[Sample retention file](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/dependency-injection/sample/App.retention.json)
