# Localization: strings for your application

> **Preview availability** — The run-summary sample requires a development SDK with Neo.Web request localization and Neo.Humanizer.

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

When the reader’s formatting culture differs from the catalogue’s, use `messages.Format("RunSummary", context.Culture, started, elapsed)`. The message still comes from the chosen catalogue. The supplied culture formats its arguments. [Neo.Web example](/features/neo-web/#request-localization)

## Label an enum for display

The orders sample declares `[Display("Order.AwaitingPayment")]` on `AwaitingPayment`. Calling `OrderStatus.AwaitingPayment.GetDisplayName(strings)` prints “Väntar på betalning” with its Swedish catalogue. A missing translation falls back to the member name. [Sample and enum definition](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/LocalizationIntro) · [Display lookup](/docs/api/Neo/Localization/EnumDisplayExtensions/method_GetDisplayName.html)

## Select a message for a file count

Call `strings.GetPlural("Files", count)`. Each resource contains a whole sentence, so both the noun and verb can change. The localizer supplies the count to `{0}`.

| Resource key | English resource | Swedish resource |
| --- | --- | --- |
| `Files.one` | `{0} file is ready.` | `{0} fil är klar.` |
| `Files.other` | `{0} files are ready.` | `{0} filer är klara.` |

With a count of 2 the Swedish message reads “2 filer är klara.” Zero uses the same form. With a custom number provider, `strings.GetPlural("Files", 1234, numbers)` can display `1·234 filer är klara.` using a `{0:N0}` placeholder. [Runnable example](https://github.com/marinasundstrom/neoCLR/tree/main/samples/humanizer) · [Plural lookup and fallback](/docs/localization.html#select-a-whole-message-by-count)

<a id="lookup-first-then-format"></a>

## Format values in a translation

The orders sample uses the Swedish template `Belopp: {0:N2}, leverans: {1:d}`. Its combined provider supplies US numeric punctuation with a middle dot for grouping and a Hebrew calendar for the delivery date.

```raven
let numbers = Culture.EnglishUnitedStates.NumberFormat.WithGroupSeparator("·")
let calendar = Culture.HebrewIsrael.DateTimeFormat.WithCalendar(Calendar.Hebrew)
let orderFormat = FormatProvider.Combine(numbers, calendar)
let date = Date.Create(2023, 9, 16)!
Console.WriteLine(strings.Format("OrderSummary", orderFormat, 1234.5m, date))
```

This prints `Belopp: 1·234.50, leverans: א׳ תשרי ה׳תשפ״ד`. For each descriptor, `Combine` tries the first provider and consults the second if the first returns `null`. To override one convention of a culture, pass the descriptor first and the culture second. [Runnable sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/LocalizationIntro)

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

The Neo.Web sample serves the same run summary in two languages. With `Accept-Language: fr-CH`, the response includes `Content-Language: fr`. The French template produces “Début : il y a 3 heures. Durée : 2 heures et 5 minutes.” The English template selects a UTC timestamp and a clock duration. A Swedish formatting preference can select the decimal comma while the message stays in English. [Run-summary sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/localization)
· [Culture and formatting](/features/globalization/)
