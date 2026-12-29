# Neo.Humanizer

Use `Ordinalize` when displaying an integer position in a list or ranking.

```raven
import Neo.Humanizer.*
import System.Globalization.*

let second = 2.Ordinalize()                    // "2nd"
let third = 3.Ordinalize(Culture.SwedishSweden) // "3:e"
```

The parameterless overload uses invariant digits and English suffixes. Pass a culture for localized digits and ordinal rules. English gives `11th` and `21st`. Swedish gives `11:e` and `21:a`. Signed integers keep their sign. Cultures without a supported suffix rule display the localized integer alone.

## Spell numbers and positions

| Code | Invariant English | Swedish (`Culture.SwedishSweden`) |
| --- | --- | --- |
| `42.ToWords(culture)` | forty-two | fyrtiotvå |
| `42.ToOrdinalWords(culture)` | forty-second | fyrtioandra |
| `42.Ordinalize(culture)` | 42nd | 42:a |

Both word methods accept the full signed `int` range. Omit the culture for invariant English. British English includes “and” in readings such as “one hundred and one”. US and invariant English use “one hundred one”. Swedish uses standalone `ett` and the ordinal forms `första` and `andra`. French also supports cardinal and ordinal words. A culture without a rule for the requested form receives localized digits. [Runnable number words sample](../../samples/humanizer/) · [Swedish CLDR spellout rules](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/sv.xml)

### Describe a position in French

For a first position, the default is masculine: `1.Ordinalize(culture)` gives `1er` and `1.ToOrdinalWords(culture)` gives `premier`. Pass `GrammaticalGender.Feminine` to get `1re` and `première`. Both genders use `21e` and `vingt-et-unième` for 21. At 90, the numeric form is `90e` in both regions. The word is `quatre-vingt-dixième` in France and `nonantième` in Switzerland. [French ordinal rules](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/fr.xml) · [Swiss French ordinal rules](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/fr_CH.xml)

### Choose Swedish en or ett

`1.ToWords(sv)` keeps the standalone form `ett`. When the number modifies a noun, pass its grammatical gender. The sample writes `en fil` (one file) and `ett brev` (one letter).

```raven
let sv = Culture.SwedishSweden
1.ToWords(sv, GrammaticalGender.Common) // en
1.ToWords(sv, GrammaticalGender.Neuter) // ett
```

The same choice gives `tjugoen` or `tjugoett` for 21. Scale words have their own agreement: one million is `en miljon` with either gender. English number words and the localized-digit fallback for other languages keep their existing forms. [Swedish CLDR cardinal rules](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/sv.xml)

## Display a counted noun

Supply the noun's singular and plural forms once. The count selects a form through Neo.Localization's cardinal rules. Digits are the default. Choose words when the phrase needs to be read aloud.

```raven
let people = CountedNoun("person", "people")
2.ToQuantity(people, Culture.EnglishUnitedStates) // 2 people

let files = CountedNoun("fil", "filer", GrammaticalGender.Common)
1.ToQuantity(files, Culture.SwedishSweden, QuantityDisplay.Words)  // en fil
21.ToQuantity(files, Culture.SwedishSweden, QuantityDisplay.Words) // tjugoen filer

let provider = FormatProvider.Combine(Culture.ArabicEgypt.NumberFormat, Culture.SwedishSweden)
2.ToQuantity(files, provider)                      // ٢ filer
1.ToQuantity(files, provider, QuantityDisplay.Words) // en fil
```

For English and Swedish integers, both 1 and −1 select the singular. Zero and 21 select the plural. Keep the two forms identical for nouns such as Swedish `brev`. The two-argument noun constructor uses the standalone number-word gender. For translated sentences, `Localizer.GetPlural` lets the resource control the whole message.

### Let a translation choose digits or words

Pass the count and the noun forms for the message's language together. These two Swedish resources present the same inbox count in different ways.

```json
{"Label": "Antal: {0:digits}", "Narration": "Du har {0:words}."}
```

```raven
let files = CountedNoun("fil", "filer", GrammaticalGender.Common)
let inbox = HumanizedQuantity(21, files)
let provider = FormatProvider.Combine(Culture.ArabicEgypt.NumberFormat, Culture.SwedishSweden)
resources.Format("Label", provider, inbox)     // Antal: ٢١ filer
resources.Format("Narration", provider, inbox) // Du har tjugoen filer.
```

An empty format or `G` also selects digits. In word mode, a neuter noun such as `brev` gives `tjugoett brev`.

### Count in French

Use the same noun with either French culture. Both give `une lettre` for one and select the singular for zero. At 71 the results differ.

| Count | France | Switzerland |
| --- | --- | --- |
| 71 | soixante-et-onze lettres | septante-et-une lettres |
| 80 | quatre-vingts lettres | huitante lettres |
| 91 | quatre-vingt-onze lettres | nonante-et-une lettres |

The Swiss profile follows CLDR's choice of `huitante`. For an exact million or milliard expressed in words, the default phrase is `de` plus the plural, as in `un million de fichiers`. Supply the fourth noun argument for elision, as in `CountedNoun("arbre", "arbres", GrammaticalGender.Masculine, "d’arbres")`. [France spellout rules](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/fr.xml) · [Swiss spellout rules](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/fr_CH.xml)

## Let the translation choose the form

Pass `HumanizedInteger(position)` as the argument to a localizer or to `String.Format`. The argument stores the signed integer. Each placeholder selects a representation using the culture supplied at formatting time.

| Placeholder | Result for 2 in English | Result for 2 in Swedish |
| --- | --- | --- |
| `{0:ordinal}` | 2nd | 2:a |
| `{0:words}` | two | två |
| `{0:ordinal-words}` | second | andra |

The three names are case-sensitive. Ordinary integer placeholders such as `{0}` and `{0:D3}` still work. In the [ranking sample](../../samples/humanizer/), English selects `ordinal` and Swedish selects `ordinal-words` for the same resource key.

## Describe dates, instants and durations

Pass a comparison value to describe when something happened. Pass a duration on its own to describe how long it took. All three extensions take an explicit culture.

| Expression | English | Swedish | French (France and Switzerland) |
| --- | --- | --- | --- |
| `published.Humanize(today, culture)` (February 29 compared with March 1) | yesterday | i går | hier |
| `start.Humanize(asOf, culture)` (09:00 UTC compared with 12:00 UTC) | 3 hours ago | för 3 timmar sedan | il y a 3 heures |
| `elapsed.Humanize(culture)` (125 minutes) | 2 hours, 5 minutes | 2 timmar, 5 minuter | 2 heures et 5 minutes |

`Date` compares calendar days. Within one day of the reference it gives yesterday, today or tomorrow. `Instant` measures elapsed time and uses the largest whole unit from days through seconds. An elapsed day is 24 hours. Differences under one second read as “now”, “nu” or “maintenant”.

`Duration` lists each nonzero component from days through seconds. It truncates fractional seconds toward zero and prefixes a negative amount with a single minus sign. Invariant culture uses English. Outside the supported languages, Date falls back to its localized display. Instant falls back to UTC text and Duration to the short `g` format. The overloads follow the distinction between calendar dates and elapsed time in [Humanizer’s temporal scenarios](https://humanizr.net/docs/scenarios/dates-times-durations-and-age/).

## Turn identifiers into labels and names

Import `Neo.Humanizer.*` to use these string extensions. Given `HTTPServerResponseID`, choose the output to suit its destination.

| Method | Output |
| --- | --- |
| `Humanize()` | HTTP server response ID |
| `ToPascalCase()` | HttpServerResponseId |
| `ToCamelCase()` | httpServerResponseId |
| `ToSnakeCase()` | http_server_response_id |
| `ToKebabCase()` | http-server-response-id |

A lowercase-to-uppercase transition begins a word. When an uppercase run meets a lowercase letter, its last capital starts the next word, as in `XMLHttpRequest` → `XML Http Request`. A run of ASCII digits forms one word. Whitespace, underscores and hyphens separate words; leading, trailing and repeated separators disappear. An empty or separator-only input produces an empty string.

Labels preserve words written entirely in capitals. Identifier conversions apply their target casing to every word. Casing uses invariant Unicode mappings and reads complete graphemes, including letters with combining marks. These operations transform spelling; adjacent acronyms without a word boundary are treated as a single word. [Humanizer's string scenarios](https://humanizr.net/docs/scenarios/strings-and-casing/)

Include `--with-humanizer` when building the native library bundle. The [consumer tests](tests/Main.rvn) exercise the extensions through a compiled library.

## Sources and coverage

Unicode CLDR supplies the locale rules. Release 48 is the comparison baseline for the sources below. Neo.Humanizer implements the supported forms in Raven, so formatting works offline and gives repeatable results across engines.

| Question | Source and how we use it |
| --- | --- |
| How do we spell a number or a position? | CLDR’s rule-based number formatting data supplies the words, agreement and regional variants. For example, 90th is `quatre-vingt-dixième` in France and `nonantième` in Switzerland. [English](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/en.xml) · [Swedish](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/sv.xml) · [French](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/fr.xml) · [Swiss French](https://github.com/unicode-org/cldr/blob/release-48/common/rbnf/fr_CH.xml) |
| Which noun form or numeric ordinal suffix applies? | Neo.Localization selects the cardinal category. Neo.Humanizer uses ordinal rules for positions and the locale’s digit-ordinal spellings for suffixes such as French `er` and `re`. [Cardinal rules](https://github.com/unicode-org/cldr/blob/release-48/common/supplemental/plurals.xml) · [Ordinal rules](https://github.com/unicode-org/cldr/blob/release-48/common/supplemental/ordinals.xml) |
| Why expose separate operations for digits, words and quantities? | .NET Humanizer provides the API precedent. In neoCLR, callers can supply the culture and carry noun forms and gender together in a `CountedNoun`. [Numbers and ordinals](https://humanizr.net/docs/scenarios/numbers-in-words-and-ordinals/) · [Inflection and quantities](https://humanizr.net/docs/scenarios/inflection-and-quantities/) |

Coverage is specific to each operation. For example, CLDR defines a French `many` cardinal category for certain multiples of a million. Today Neo.Localization selects `one` or `other` for French, and a counted noun supplies two forms. [Implemented plural rules](../Neo.Localization/src/Neo.Localization.Abstractions/Neo/Localization/PluralRules.rvn)

When updating a locale, record the upstream release and rule file, compare the affected forms with the previous baseline, and add expected strings for any changed behavior. Run the same examples on the interpreter and JIT. The French tests include gender at 1, compounds at 21 and regional changes at 70, 80 and 90. [Consumer tests](tests/Main.rvn)


French relative-time terms and past/future patterns follow the [CLDR 48 French date fields](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-dates-full/main/fr/dateFields.json). Civil dates use numeric counts starting at two days in either direction. Instants use an elapsed count starting at one whole second. French durations follow the [CLDR unit list patterns](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-misc-full/main/fr/listPatterns.json), with commas between earlier components and “et” before the last.

## Relative dates in messages

Pass `HumanizedDate(published, comparisonDate)` to `String.Format` or to a localizer. The resource chooses `{0:relative}` for wording such as “yesterday” or “i går”, or a date pattern such as `{0:dddd d MMMM yyyy}` for an absolute date. A plain `{0}` uses the ordinary date format for the supplied culture. Relative wording is available in English, Swedish and French. In France and Switzerland the three adjacent days read “hier”, “aujourd’hui” and “demain”. Larger differences use a count, such as “il y a 2 jours” or “dans 2 jours”. Other languages use the same fallback as `Date.Humanize`, the absolute date in the requested culture.

## Elapsed time in translated messages

A combined provider can select Swedish wording and Egyptian Arabic digits for both relative arguments. A date twelve days in the past displays as `för ١٢ dagar sedan`, and an instant one hour ahead displays as `om ١ timme`.

Pass `HumanizedInstant(start, asOf)` and `HumanizedDuration(elapsed)` as arguments. Each translation selects its own presentation.

For a humanized duration, the provider’s culture selects unit names and plurals. Its number conventions supply the digits and negative sign. For example, `FormatProvider.Combine(Culture.ArabicEgypt.NumberFormat, Culture.SwedishSweden)` renders 62 minutes as `١ timme, ٢ minuter`. Temporal unit names use the same cardinal rule as counted nouns. For example, a duration below one second displays as `0 seconds` in English, `0 sekunder` in Swedish and `0 seconde` in French.

| Argument | Wording | Standard formats |
| --- | --- | --- |
| Instant | `{0:relative}` uses the supplied comparison instant. | `{0}`, `G`, `O` and `o` display the canonical UTC timestamp at the original tick precision. |
| Duration | `{1:humanized}` describes whole components in the formatting provider’s culture. | `{1}` and `c` use the constant format. `g` and `G` use the supplied culture. The `t` and `T` aliases also follow Duration. |
