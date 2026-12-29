# Humanizing values with Neo.Humanizer

Neo.Humanizer turns typed values into phrases such as “forty-two”, “yesterday” and “2 hours ago”. Choose the reader’s culture and, for relative time, supply the instant or date you’re comparing against.

## Spell a number or a position

Import `Neo.Humanizer.*` and choose the form your reader needs. The sample displays the same value three ways.

| Raven | English (US) | Swedish |
| --- | --- | --- |
| `42.ToWords(culture)` | forty-two | fyrtiotvå |
| `42.ToOrdinalWords(culture)` | forty-second | fyrtioandra |
| `42.Ordinalize(culture)` | 42nd | 42:a |

Omit the culture for invariant English or pass a culture such as `Culture.SwedishSweden`. Languages without spellout rules display localized digits. In French rankings, `1.ToOrdinalWords(culture, GrammaticalGender.Feminine)` gives “première” in both regions. [Number words sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/humanizer) · [Word extensions](/docs/api/Neo/Humanizer/IntegerWordExtensions/) · [Locale sources and coverage](https://github.com/marinasundstrom/neoCLR/blob/main/extensions/Neo.Humanizer/README.md#sources-and-coverage) · [Ordinalize overloads](/docs/api/Neo/Humanizer/IntegerOrdinals/method_Ordinalize.html)

For a counted noun, supply its Swedish grammatical gender. `1.ToWords(sv, GrammaticalGender.Common)` gives “en” for “en fil”. Select `Neuter` for “ett brev”. With culture alone, the standalone form is “ett”. [GrammaticalGender](/docs/api/Neo/Humanizer/GrammaticalGender/)

For a short count label, supply the noun forms together. With `let people = CountedNoun("person", "people")`, `2.ToQuantity(people, Culture.EnglishUnitedStates)` gives “2 people”. Select `QuantityDisplay.Words` to get “two people”. A provider combining Egyptian Arabic number conventions with Swedish culture displays “٢ filer” in digits and “två filer” in words. With a feminine French noun, the same count of 71 gives “soixante-et-onze lettres” in France and “septante-et-une lettres” in Switzerland. [Counted-noun API](/docs/api/Neo/Humanizer/QuantityExtensions/method_ToQuantity.html)

When a translation should choose the display, pass `HumanizedQuantity(21, files)` with the Swedish forms `fil` and `filer`. The resource `Antal: {0:digits}` can then display “Antal: ٢١ filer” with Egyptian Arabic digits, while `Du har {0:words}.` displays “Du har tjugoen filer.” [HumanizedQuantity API](/docs/api/Neo/Humanizer/HumanizedQuantity/) · [Serve a counted message in Neo.Web](/features/neo-web/#request-localization)

For a translated ranking, pass `HumanizedInteger(2)` to the localizer. The English resource uses `You finished {0:ordinal}.` and prints “You finished 2nd.” The Swedish resource uses `Du kom på {0:ordinal-words} plats.` and prints “Du kom på andra plats.” With `FormatProvider.Combine(Culture.ArabicEgypt.NumberFormat, Culture.SwedishSweden)`, the same rank displays as `٢:a` for `ordinal` and `andra` for `ordinal-words`. A resource can also use `{0:words}` for a count such as “two” or “två”. [HumanizedInteger API](/docs/api/Neo/Humanizer/HumanizedInteger/)

## Describe when and for how long

A post from February 29 reads as “yesterday” to someone viewing it on March 1. Pass both dates and the reader's culture to get that label.

```raven
let published = Date.Create(2024, 2, 29)!
let today = Date.Create(2024, 3, 1)!
published.Humanize(today, Culture.SwedishSweden) // "i går"
```

To give the translation control over the date, pass `HumanizedDate(published, today)` as the message argument. The English resource uses `Published {0:relative}.` and prints “Published yesterday.” The Swedish resource uses `Publicerad {0:dddd d MMMM yyyy}.` and prints “Publicerad torsdag 29 februari 2024.” The French resource uses `Publié {0:relative}.` and prints “Publié hier.” In France and Switzerland the same placeholder can display “aujourd’hui”, “demain” or a count such as “il y a 2 jours”. [HumanizedDate API](/docs/api/Neo/Humanizer/HumanizedDate/)

For timestamps, compare two instants to express elapsed time, such as “3 hours ago”. Supply a culture to display a duration. For example, 125 minutes reads as “2 hours, 5 minutes” in English, “2 timmar, 5 minuter” in Swedish, or “2 heures et 5 minutes” in French. Comparing the same two instants in reverse order changes “il y a 3 heures” to “dans 3 heures”. [Runnable sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/humanizer) · [Date](/docs/api/Neo/Humanizer/DateHumanization/) · [Instant](/docs/api/Neo/Humanizer/InstantHumanization/) · [Duration](/docs/api/Neo/Humanizer/DurationHumanization/)

A translated run summary can use the same two arguments differently. The French resource selects `{0:relative}` and `{1:humanized}` to show when a run started and how long it took. The Swedish resource uses `{0:O}` and `{1:c}` for the UTC timestamp and elapsed clock time. [HumanizedInstant](/docs/api/Neo/Humanizer/HumanizedInstant/) · [HumanizedDuration](/docs/api/Neo/Humanizer/HumanizedDuration/)

## Turn an identifier into a label

With `Neo.Humanizer.*` imported, `"HTTPServerResponseID".Humanize()` produces “HTTP server response ID”. The splitter recognizes the start of “Server” after “HTTP” and keeps both acronyms visible in the label.

Use the same words for a route segment with `ToKebabCase()` (`http-server-response-id`) or a field name with `ToSnakeCase()` (`http_server_response_id`). PascalCase and camelCase conversions are available too. [Sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/humanizer) · [Identifier casing API](/docs/api/Neo/Humanizer/IdentifierCasing/)

See [request localization](/features/neo-web/#request-localization) for a web endpoint that serves the same run summary in two languages.
