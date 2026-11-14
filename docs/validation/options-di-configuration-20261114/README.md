# Options configuration resolved through DI — 2026-11-14

BindConfiguration resolves Configuration from the service provider, deferring both
the named binding step and recurring reload source. OptionsIntro's AddGreeting now
accepts only an options callback. Its host registers Configuration once; Neo.Web
already does so during Build. No intermediate container or ambient global is used.

All nine contract/sample cases pass on macOS ARM64 in interpreter, JIT and native.
Added contracts cover registration before Configuration, named section and empty-root
binding, callback ordering after binding, reload replacement, stable prior values,
external root ownership and recoverable missing-Configuration resolution. The sample
covers JSON/environment plus code overrides before and after reload. Previous library
contracts remain included. Four native snapshot checks and the reference/source check
pass after refreshing from the matching bundle; no website build was run.

The bundle is composed by the Options foundation composer from its qualified bundle,
rebuilding Neo.Options.Configuration with bundled Raven 4f7619fd8-working. Local inputs:
`target/options-di-configuration-20261114/bundle`. Reproduce with `validate-options.py`
and `--bundle <matching-bundle> --output <fresh-directory>`. Results retain source and
binary fingerprints. The internal concrete binding adapter avoids the current
compiler's unsupported nested generic closure capture; no compiler source changes.

See [the design comparison](../../design/options-foundation.md#configuration-resolved-through-di)
and [API contract](../../../api-docs/options.md). Typed explicit binding remains required;
configuration ownership and startup-versus-live framework policy remain explicit.
