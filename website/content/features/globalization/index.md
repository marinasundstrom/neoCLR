# Globalization: cultures, languages and calendars

> **Preview availability** — The formatter examples use the development SDK.

A culture determines how a value is displayed, including digit shapes, separators and date order. A calendar determines the year, month and day for a date. Choose each independently when preparing text for a reader.

## A day in two calendars

September 16, 2023 in the Gregorian calendar is 1 Tishri 5784 in the Hebrew calendar. This example constructs the date once, then prints it three ways:

```raven
{{DATE_FORMAT_SAMPLE}}
```

```text
2023-09-16
א׳ תשרי ה׳תשפ״ד 12:34:56.0000000
5784-01-01T12:34:56.0000000
```

The last line uses Latin digits but still contains Hebrew calendar fields. To serialize a Gregorian date, explicitly select the Gregorian calendar. `Culture.HebrewIsrael` defaults to Gregorian. [Download the calendar sample](../../samples/library-date-formatting.rvn)

The formatting sample uses the same date with a Swedish pattern:

```raven
dates.Format(newYear, "dddd d MMMM yyyy", Culture.SwedishSweden)
```

It prints `lördag 16 september 2023`. Use `ddd` and `MMM` for abbreviated names. With the Hebrew calendar, the month name follows the selected year, including Adar I and Adar II in leap years. [Date formatting reference](/docs/api/System/Globalization/DateTimeFormat/)

## Explicit preferences or system discovery

Pass a `Culture` to the formatter for an explicit choice. Use `Culture.Current` for the host preference or a fixed provider for repeatable output. [Culture API](/docs/api/System/Globalization/Culture/)

<a id="monetary-values-development"></a>

## Display a price in two cultures

A price of 1234.5 US dollars keeps its denomination when the reader changes language. In the formatting sample, the same `Money` value is printed four times:

```raven
{{MONEY_DISPLAY_SAMPLE}}
```

| Reader’s culture | Symbol | Currency code |
| --- | --- | --- |
| English (US) | `$1,234.50` | `USD 1,234.50` |
| Swedish (Sweden) | `1 234,50 US$` | `1 234,50 USD` |

Both rows display the same US dollar amount. Rounding the display preserves
the stored amount; changing the culture does not convert currencies.
[Formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting) · [Monetary API](/docs/text-numbers.html)

## Read numbers as your users do

- In Hindi (India), `12345678.90` displays as `1,23,45,678.90` with `N2`. From the right, the first group contains three digits and each preceding full group contains two.
- In French (Switzerland), the same amount displays as `12 345 678,90` with `N2` and `12 345 678.90 CHF` as currency. The group separator is a narrow no-break space.
- In Arabic (Egypt), a debit displays as `؜-١٬٢٣٤٫٥٠`. The output preserves direction marks along with the Arabic-Indic digits and separators. `Language.IsRightToLeft` exposes the preferred writing direction; the UI controls layout.

<a id="composable-utf-8-formatting-development"></a>

## Spell a number or a position

Import `Neo.Humanizer.*` and choose the form your reader needs. The sample displays the same value three ways.

| Raven | English (US) | Swedish |
| --- | --- | --- |
| `42.ToWords(culture)` | forty-two | fyrtiotvå |
| `42.ToOrdinalWords(culture)` | forty-second | fyrtioandra |
| `42.Ordinalize(culture)` | 42nd | 42:a |

Omit the culture for invariant English or pass a culture such as `Culture.SwedishSweden`. Languages without spellout rules display localized digits. For rankings, `1.ToOrdinalWords(culture, GrammaticalGender.Feminine)` gives “première” in both regions. [Number words sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/humanizer) · [Word extensions](/docs/api/Neo/Humanizer/IntegerWordExtensions/) · [Locale sources and coverage](https://github.com/marinasundstrom/neoCLR/blob/main/extensions/Neo.Humanizer/README.md#sources-and-coverage) · [Ordinalize overloads](/docs/api/Neo/Humanizer/IntegerOrdinals/method_Ordinalize.html)

For a counted noun, supply its Swedish grammatical gender. `1.ToWords(sv, GrammaticalGender.Common)` gives “en” for “en fil”. Select `Neuter` for “ett brev”. With culture alone, the standalone form is “ett”. [GrammaticalGender](/docs/api/Neo/Humanizer/GrammaticalGender/)

For a short count label, supply the noun forms together. With `let people = CountedNoun("person", "people")`, `2.ToQuantity(people, Culture.EnglishUnitedStates)` gives “2 people”. Select `QuantityDisplay.Words` to get “two people”. With a feminine French noun, the same count of 71 gives “soixante-et-onze lettres” in France and “septante-et-une lettres” in Switzerland. [Counted-noun API](/docs/api/Neo/Humanizer/QuantityExtensions/method_ToQuantity.html)

For a translated ranking, pass `HumanizedInteger(2)` to the localizer. The English resource uses `You finished {0:ordinal}.` and prints “You finished 2nd.” The Swedish resource uses `Du kom på {0:ordinal-words} plats.` and prints “Du kom på andra plats.” A resource can also use `{0:words}` for a count such as “two” or “två”. [HumanizedInteger API](/docs/api/Neo/Humanizer/HumanizedInteger/)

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

## Write a formatted value into UTF-8

The optional Neo.Units library uses the same writer for a quantity and its unit. In Swedish, 2,400.5 metres displays as `2,40 km`. For full names, British English displays whole kilometres as `1 kilometre` or `2 kilometres`. The formatter selects the name after rounding to the requested precision. Supply a Neo.Localization localizer to override individual unit patterns. Missing translations fall back to the packaged catalogue for the requested culture.

A distance created with `Length.FromKilometers(5m)` displays as `3.11 mi` with `LengthUnit.Miles` and two fractional digits. Read its `Miles` property to use the conversion in a calculation.

Divide a `Length` by a `Duration` to calculate a `Speed`. Multiplying that speed by a duration gives a `Length`. A speed carries its unit through conversion. The same value can be displayed in kilometres per hour or metres per second.

```raven
func FormatQuantity<T>(value: T, unit: T::Unit, culture: Culture) -> string where T: Neo.Units.Quantity {
    return value.ToString(unit, UnitDisplay.FullName, culture)
}

let speed = Speed.FromKilometersPerHour(36m)
Console.WriteLine(speed.ToString())
Console.WriteLine(FormatQuantity(speed, SpeedUnit.KilometersPerHour, Culture.EnglishUnitedKingdom))
```

The helper accepts either quantity. Its associated unit type requires a `SpeedUnit` for a speed and a `LengthUnit` for a length. The two lines print `10 m/s` and `36.0 kilometres per hour`. For a road speed, `Speed.FromKilometersPerHour(96.56064m)` displays as `60 mph` with `SpeedUnit.MilesPerHour`, or `60 miles per hour` with British English full names. Length and Speed are record structs. Equality uses the stored SI quantity, so 36 km/h compares equal to 10 m/s. A length follows the same convention: `Length(2.50m).ToString()` prints `2.50 m`. [Neo.Units API](/docs/api/Neo/Units/) · [Formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

Pass a length or speed directly to a translated placeholder. With the Swedish template
`Sträcka: {0}, fart: {1}`, a length of 2.50 metres and speed of 1.5 metres per second
display as `Sträcka: 2,50 m, fart: 1,5 m/s`. A translation can also select
the display unit. For a one-mile trip, Swedish `Sträcka: {0:km}` prints
`Sträcka: 1,609344 km` and US English `Distance: {0:mi}` prints `Distance: 1 mi`.
Use `{0:mi:name}` for a localized full name such as `1 mile` or `2 miles`.
A final precision suffix sets the fractional digits after conversion. For example,
`{0:km:F2}` shows one mile as `1,61 km` in Swedish, and `{0:mi:name:F0}`
shows 1.4 miles as `1 mile` in US English.
Plain interpolation keeps the invariant
decimal point. [Neo.Units formatting examples](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

### Compare a reading and a temperature change

Subtract two `Temperature` readings to get a signed `TemperatureDelta`.
For a room at 20 °C and a cellar at 10 °C, the Fahrenheit placeholder
`{0:°F:F0}` displays the cellar as `50 °F` and the difference as `18 °F`.
The difference uses only the scale factor. [Formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

### Print shipping labels in kilograms and pounds

The shipping-label sample uses [Mass](/docs/api/Neo/Units/Mass/) from Neo.Units. It reads 1250 grams and passes
the quantity to two translations of the same key. Swedish prints
`Paketets vikt: 1,25 kilogram`. US English prints `Shipping weight: 2.8 pounds`.
The resource chooses the unit and precision. The app registers a JSON converter
for storage and transport. A shipment received in grams is written as
`{"Weight":{"value":1.25,"unit":"kg"}}` in either culture. [Shipping-label sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/shipping-labels)

### Read a quantity

`Length.Parse("1,5 km", Culture.SwedishSweden)` reads a decimal comma and
returns 1500 metres. `Speed.Parse("36 km/h", Culture.Invariant)` returns
10 metres per second. Match the result to distinguish an invalid number
from an unsupported unit symbol. [Neo.Units API](/docs/api/Neo/Units/)

<a id="render-a-captured-reading-in-two-cultures-development"></a>

## Render a captured reading in two cultures

A meter reading can be taken once and displayed in several languages. Raven on neoCLR captures the values in `FormattableText`. With `System.Text.*` imported, call `Render` with each culture. The first reading displays as `1.00` with invariant formatting and `1,00` in Swedish. Rendering again leaves the meter’s read count unchanged. [Compare the neoCLR and .NET samples](https://github.com/marinasundstrom/neoCLR/tree/main/samples/interpolation-capture)

<a id="common-person-names-development"></a>
<a id="japanese-name-display-development"></a>

## Display a person’s name

`PersonNameFormatter` uses the preferred display spelling when supplied. Otherwise it joins the given, middle and family fields that are present. This handles both `Ayu` and `Ana María García López`.

For a Japanese name, the application can supply both spellings: `JapaneseName("山田", "花子", "Hanako Yamada")` displays as `山田花子` in native mode and `Hanako Yamada` in international mode. Without a preferred international spelling, both modes retain the original script. [Name formatting](/docs/text-numbers.html#japanese-names)

## Contracts and limits

Hebrew calendar operations cover complete years 5344–5999 with Tishri as month one. Formatting outside the supported calendar range returns an error. Date parsing supports numeric Gregorian conventions; a rendered Hebrew date with a month name cannot be parsed back with that API. The Egyptian Arabic date and clock parsers accept both Arabic-Indic and ASCII digits. [Date and time examples](/features/time/)

## Localization is independent

Use `Neo.Localization` to choose a translated message, and a culture to format the values inserted into it. A Neo.Web app can select the UI language and formatting culture per request. [Resource lookup](/features/localization/) · [Request localization](/features/neo-web/#request-localization)
