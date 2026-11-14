# Options DI registration callbacks — 2026-11-14

The author clarified that the sample should register options through an extension
method and accept a lambda like ASP.NET Core feature registration.

OptionsIntro now calls `services.AddGreeting(section, options => { options.Repeat = 3 })`.
The extension composes AddOptions, Bind, Configure and AddSingleton; GreetingService
receives OptionsMonitor through its constructor. The callback runs after binding
for each fresh instance, so its value overrides configuration on initial creation
and reload. Existing cached options/snapshots retain their original instances.
No new library API or lifetime behavior is introduced.

The focused sample validator runs JSON defaults and environment overrides in native,
interpreter and JIT on macOS ARM64. JSON supplies Repeat=2 and the environment variant
supplies Repeat=7; both produce Repeat=3 initially and after reload. Greeting still
follows JSON/environment. The JSON file is unchanged. Results fingerprint the sample
sources, validator and the previously qualified Options bundle.

```sh
python3 scripts/validate-options.py --bundle target/options-20261114/bundle \
  --output <fresh-directory> --component sample
```

The earlier no-callback extension build was superseded by this author clarification;
its results are not used to qualify the callback. Unchanged library contracts, API
snapshots and backend bounds reuse [the foundation evidence](../options-20261114/README.md).
