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

## Explicit preferences or system discovery

Pass a `Culture` to a formatter when the application knows the reader’s preferences. For host defaults, `Culture.Current` resolves the system preference to one of eight built-in profiles: invariant, Swedish (Sweden), Hebrew (Israel), English (UK and US), Hindi (India), Arabic (Egypt), and French (Switzerland). A `SystemCultureProvider` exposes the reported name and whether the selected profile is a fallback. Use a `FixedCultureProvider` for repeatable output. [Culture API](/docs/api/System/Globalization/Culture/)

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

Display rounding leaves the stored decimal amount intact. The currency catalog includes SEK, ILS, GBP, USD, EUR, JPY, INR, EGP and CHF, with XXX for an unspecified currency. Exchange rates and cash rounding are outside its scope. [Formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting) · [Monetary API](/docs/text-numbers.html)

## Read numbers as your users do

- In Hindi (India), `12345678.90` displays as `1,23,45,678.90` with `N2`. From the right, the first group contains three digits and each preceding full group contains two.
- In French (Switzerland), the same amount displays as `12 345 678,90` with `N2` and `12 345 678.90 CHF` as currency. The group separator is a narrow no-break space.
- In Arabic (Egypt), a debit displays as `؜-١٬٢٣٤٫٥٠`. The output preserves direction marks along with the Arabic-Indic digits and separators. `Language.IsRightToLeft` exposes the preferred writing direction; the UI controls layout.

<a id="composable-utf-8-formatting-development"></a>

## Write a formatted value into UTF-8

An application-defined `LengthFormatter` passes the number to a decimal formatter, then appends the unit to the same writer. In Swedish the sample renders 2,400 metres as `2,40 km`. If the suffix cannot fit, the writer restores its position to the start of the length. Use `Format` when the caller needs a string. [FormatWriter and nested formatting](/docs/text-numbers.html#composable-utf-8-formatting-development)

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
