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

A captured date can also use the selected calendar at render time. In the [interpolation sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/interpolation-capture), `appointment.Render(hebrew)` displays `Date: א׳ תשרי ה׳תשפ״ד`. Passing the same culture’s Gregorian descriptor displays `Date: 16.09.2023`.

## Explicit preferences or system discovery

Pass a `Culture` to the formatter for an explicit choice. Use `Culture.Current` for the host preference or a fixed provider for repeatable output. [Culture API](/docs/api/System/Globalization/Culture/)

To select only numeric conventions, pass a `NumberFormat` directly. This prints `1 234,50 m` with a Swedish grouping space and decimal comma.

```raven
let numbers = Culture.SwedishSweden.NumberFormat
Console.WriteLine(String.Format(numbers, "{0:N2} m", 1234.5m))
```

A message containing a date as well uses the current culture for the date. The numeric formatter asks only for number conventions. A formatter can request its own descriptor or pass the provider to a nested formatter. Fields that need a fallback culture share one selection for the message. [FormatProvider API](/docs/api/System/FormatProvider/)

To change grouping for one display, derive a descriptor with `WithGroupSeparator`. With Swedish conventions, `1234567.5m.ToString("N2", grouped)` displays `1·234·567,50` when `grouped` uses a middle dot. The same descriptor works in `String.Format` and with grouped length formatting. [Formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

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

<a id="spell-a-number-or-a-position"></a>
<a id="describe-when-and-for-how-long"></a>
<a id="turn-an-identifier-into-a-label"></a>
<a id="write-a-formatted-value-into-utf-8"></a>
<a id="compare-a-reading-and-a-temperature-change"></a>
<a id="print-shipping-labels-in-kilograms-and-pounds"></a>
<a id="read-a-quantity"></a>

## Format quantities and reader-facing phrases

Use [Neo.Units](/features/units/) to convert measurements and select a display unit for each translation. Use [Neo.Humanizer](/features/humanizer/) to spell out numbers, describe elapsed time and turn identifiers into labels. Both use the formatting culture you supply.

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
