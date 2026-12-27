# Localization: strings for your application

> **Preview availability** — The elapsed-time sample requires a development SDK with request localization.

Use `Neo.Localization` to look up a message by key. A regional catalogue can
override a single message while the rest come from the language or invariant
catalogue. The culture used to format numbers and dates stays the same throughout
that lookup.

<a id="try-it"></a>
<a id="choose-a-directory-and-optional-scope"></a>

## Follow a resource key through fallback

The Swedish resource example loads the `FeatureX` scope with
`provider.Load(Culture.SwedishSweden, "FeatureX")`. For **each key**, the provider
looks first in `FeatureX.sv-SE.json`, then in `FeatureX.sv.json`, then in
`FeatureX.json`. These lookups all use the same localizer:

| Lookup | First file containing the key | Displayed text |
| --- | --- | --- |
| `strings["regional"]` | `FeatureX.sv-SE.json` | `scoped sv-SE` |
| `strings["neutral"]` | `FeatureX.sv.json` | `scoped sv` |
| `strings["invoice", 12]` | `FeatureX.json` | `Totalt 12,00` |

The invoice template in the last file is `Totalt {0:F2}`. Lookup reaches the
invariant file, but the localizer still formats the amount with the Swedish
decimal comma. Without a scope, the same search uses `sv-SE.json`, `sv.json`
and `invariant.json`. [Browse the example catalogues](https://github.com/marinasundstrom/neoCLR/tree/main/extensions/Neo.Localization/test/Neo.Localization.Tests/resources)

<a id="lookup-first-then-format"></a>
<a id="small-json-catalogues"></a>

## Handle a missing translation

A catalogue is a flat UTF-8 JSON object with case-sensitive string keys and
string values. Dots in keys are literal. A missing file is skipped; an empty
translation is a deliberate value and stops the search. If every catalogue lacks
the key, the indexer displays the key itself. Use `Find` to receive `None`
instead. A missing-key handler can report an exhausted display lookup without
reporting successful fallbacks.

Set `fallbackToInvariant: false` when language-specific catalogues must supply
the translations. Explicitly requesting `Culture.Invariant` still loads the
invariant catalogue. Each file supports up to 64 KiB and 4,096 entries.
[Catalogue format, errors and diagnostics](/docs/localization.html)

## Use a localizer through dependency injection

The extensions sample injects `Localizer<GreetingService>` into its greeting
service. The factory uses the type name as the scope and loads
`resources/GreetingService.json`. The service reads the name from configuration
and supplies it to the translation:

```raven
{{LOCALIZED_GREETING_SAMPLE}}
```

With the sample settings, the message is `Hej Ada! Logging and localization are composed through DI.`
The sample project includes native constructor retention for DI activation.
[Run the extensions sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions)
· [Choose the greeting name in configuration](/features/configuration/)

<a id="a-bounded-foundation"></a>

## Choose the message language for a web request

The Neo.Web elapsed-time sample offers English and French messages, with US or
Swedish formatting. A request with `Accept-Language: fr-CH, sv;q=0.8` receives
`Content-Language: fr` and the body `0:00:01,5 de temps écoulé`. French supplies
the sentence and Swedish supplies the decimal comma. With US formatting the
same template yields `0:00:01.5 de temps écoulé`. [Elapsed-time sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/localization)
· [Culture and formatting](/features/globalization/)
