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

## Label an enum for display

The orders sample declares `[Display("Order.AwaitingPayment")]` on `AwaitingPayment`. Calling `OrderStatus.AwaitingPayment.GetDisplayName(strings)` prints “Väntar på betalning” with its Swedish catalogue. A missing translation falls back to the member name. [Sample and enum definition](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/LocalizationIntro) · [Display lookup](/docs/api/Neo/Localization/EnumDisplayExtensions/method_GetDisplayName.html)

## Select a message for a file count

Call `strings.GetPlural("Files", count)`. Each resource contains a whole sentence, so both the noun and verb can change. The localizer supplies the count to `{0}`.

| Resource key | English resource | Swedish resource |
| --- | --- | --- |
| `Files.one` | `{0} file is ready.` | `{0} fil är klar.` |
| `Files.other` | `{0} files are ready.` | `{0} filer är klara.` |

With a count of 2 the Swedish message reads “2 filer är klara.” Zero uses the same form. [Runnable example](https://github.com/marinasundstrom/neoCLR/tree/main/samples/humanizer) · [Plural lookup and fallback](/docs/localization.html#select-a-whole-message-by-count)

<a id="lookup-first-then-format"></a>
<a id="small-json-catalogues"></a>

## Handle a missing translation

A catalogue is a flat UTF-8 JSON object with case-sensitive string keys and
string values. Dots in keys are literal. A missing file is skipped; an empty
translation is a deliberate value and stops the search. If every catalogue lacks
the key, the indexer displays the key itself. Use [`Find`](/docs/api/Neo/Localization/Localizer/method_Find.html) to receive `None`
instead. A missing-key handler can report an exhausted display lookup without
reporting successful fallbacks.

Set `fallbackToInvariant: false` when language-specific catalogues must supply
the translations. Explicitly requesting `Culture.Invariant` still loads the
invariant catalogue.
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
