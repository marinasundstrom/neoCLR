# Globalization: cultures, languages and calendars

Culture describes language and
formatting preferences. Calendar defines date arithmetic and the interpretation of
year, month and day. You can choose each independently.

## A day in two calendars

Gregorian September 16, 2023 is Hebrew 1 Tishri 5784. Date stores the same absolute day
in both cases: Calendar.CreateDate creates it from calendar fields; GetYear, GetMonth
and GetDay project it into another calendar. Conversion works both ways without
formatting and parsing strings. Date's own Year, Month and Day are Gregorian.

Israel uses both calendars. Culture.HebrewIsrael defaults to Gregorian; selecting
Calendar.Hebrew retains Hebrew language and changes the calendar representation.
Swedish formatting uses the Gregorian calendar, rather than a separate Swedish calendar.

```raven
{{DATE_FORMAT_SAMPLE}}
```

This tested example outputs:

```text
2023-09-16
א׳ תשרי ה׳תשפ״ד 12:34:56.0000000
5784-01-01T12:34:56.0000000
```

[Download the complete Raven example →](../../samples/library-date-formatting.rvn)

## Render a captured reading in two cultures (development)

Raven on neoCLR can capture an interpolated reading as `FormattableText`. Import `System.Text.*` to use the formatting extensions. Call `Render` for a string or `TryRender` to append to an existing UTF-8 writer.
Rendering the same capture with invariant and Swedish cultures displays
`1.00` and `1,00` without reading the meter again. Raven on .NET supports the
same workflow with `FormattableString`. [Compare the runnable samples](https://github.com/marinasundstrom/neoCLR/tree/main/samples/interpolation-capture).

## Explicit preferences or system discovery

Culture.Invariant, Culture.SwedishSweden and Culture.HebrewIsrael are immutable
profiles. Each exposes Language, DefaultCalendar and DateTimeFormat. Date.ToString()
uses Culture.Current; Date.ToString(culture) makes the choice explicit.
DateTimeFormat.WithCalendar returns a formatter with the requested calendar.

CultureProvider allows injection. FixedCultureProvider supplies a chosen culture;
SystemCultureProvider snapshots the host's preferred locale. PreferredCultureName
preserves the reported name. Current resolves Swedish, Hebrew, Hindi, Egyptian Arabic, Swiss French and the supported English regions, with invariant fallback. IsFallback reports an approximation or fallback.
Culture.Current reads the system preference afresh, without mutable thread-local state.

## Contracts and limits

Like .NET, calendar rules are separate from cultural presentation. This smaller API
uses Date and Result for invalid calendar operations, with immutable formatting
selection. The built-in culture catalog contains eight profiles.

Hebrew supports complete years 5344–5999, civil month numbering with Tishri first,
and fixed calculated calendar rules. It does not determine religious sunset boundaries.
FormatDate and FormatLocalDateTime return errors outside the selected calendar range.
Hebrew presentation includes month names and traditional Hebrew numerals; time remains
24-hour numeric with seven fractional digits. Invariant Hebrew output uses Latin
digits for Hebrew fields and is **not a Gregorian ISO serialization format**.

System discovery was tested on macOS; Windows/Linux adapters have not been exercised.
Preferred language discovery does not promise OS regional pattern overrides.
Date, TimeOfDay and LocalDateTime Parse overloads accept the three
numeric Gregorian culture formats, with current or explicit culture and typed errors.
They preserve up to seven fractional-second digits. General format strings,
non-Gregorian parsing, timezone rules and bidirectional layout remain unsupported. The UI controls text direction when embedding Hebrew output.

## Localization is independent

`Neo.Localization` provides string lookup independently of cultural formatting.
See [localization](/features/localization/) for JSON resources, typed scopes,
per-key fallback and optional missing-key diagnostics.

[API reference →](../../docs/namespaces.html) · [Date/time APIs →](../time/)
· [Design comparisons and evidence →](https://github.com/marinasundstrom/neoCLR/blob/main/docs/calendar-globalization.md)

Development Formattable now receives the existing Culture explicitly. Culture-first
String.Format overloads and bounded date/time/duration formats connect composite
formatting to these policies. See [supported time formats](/features/time/).
This does not add numeric format providers or general locale-pattern data.


## Monetary values (development)

Use `Money`, a record struct combining Decimal and Currency, to keep
money's denomination with its value. Both named `let Money(amount, currency) = money`
and unnamed `let (amount, currency) = money` deconstruct the record. Parsing returns that record; equality and
hashing include both components. Construction preserves precision, and changing
the formatting culture never changes the currency. Display rounding leaves the
stored amount untouched. Decimal C formatting remains a lower-level convenience.

The bounded catalog covers SEK, ILS, GBP, USD, EUR, JPY, INR, EGP and CHF, with XXX for unspecified
currency. Exact expected-currency parsing and culture formatting cover the eight
built-in profiles. Exchange rates, cash rounding and full locale data are outside
this foundation. See the [monetary API reference](/docs/text-numbers.html).

`Language.IsRightToLeft` exposes the default writing direction of Hebrew and Arabic; the other
supported languages default to left-to-right. It does not perform bidi layout.

## Composable UTF-8 formatting (development)

An application can supply a typed formatter for a domain value and pass its culture to a nested numeric formatter. The Length sample calls `formatter.Format(value, options, culture)` to produce the string `2,40 km`. Both formatters write into the same UTF-8 buffer. If the suffix cannot fit, FormatWriter restores the cursor to the start of the length. [Formatting contracts and sample](/docs/text-numbers.html#composable-utf-8-formatting-development)

MoneyFormatter writes a Money value to the same destination. A USD price of 1234.5 displays as `$1,234.50` in en-US and `1 234,50 US$` in sv-SE. Select `CurrencyDisplay.Code` for `USD 1,234.50` and `1 234,50 USD` respectively.

Hindi (India) groups the units end of a number in threes and the remaining digits in pairs. With `Culture.HindiIndia`, 12345678.90 formats as `1,23,45,678.90` with N2 and `₹1,23,45,678.90` with C. This profile covers numeric and currency conventions. Dates and times use invariant rules.

Arabic (Egypt) uses Arabic-Indic digits and separators. With `Culture.ArabicEgypt`, N2 renders a debit of 1234.50 as `؜-١٬٢٣٤٫٥٠`. Currency formatting puts the symbol or code after the amount. The sample includes both representations and preserves the direction marks in each. [Numeric formatting reference](/docs/text-numbers.html)

French (Switzerland) uses distinct decimal separators for ordinary and monetary values. In `Culture.FrenchSwitzerland`, 1234.5 displays as `1 234,50` with N2 and `1 234.50 CHF` with C. The space within the number is narrower than the space before the currency.

For Single and Double, the N format applies grouping after rounding and allocates the result string once. This includes Indian grouping, Swiss narrow spaces and Arabic-Indic digits.

## Common person names (development)

PersonName is the default structured name for applications. PersonNameFormatter renders a supplied preferred display spelling, or joins the given, middle and family names that are present. The same formatter handles a single name such as `Ayu` and a multi-part name such as `Ana María García López`. JapaneseName.ToPersonName carries native-script fields and the complete preferred international spelling into this model. [Person name API](/docs/text-numbers.html#common-person-names)

## Japanese name display (development)

A JapaneseName holds a family name, a given name and an optional preferred international spelling. With `JapaneseName("山田", "花子", "Hanako Yamada")`, JapaneseNameFormatter renders `山田花子` for native display and `Hanako Yamada` for international display. Without a preferred spelling, both display modes retain the native form. [Name formatting reference](/docs/text-numbers.html#japanese-names)

Development after Preview 20 also supports composing GUIDs and integer values into the same UTF-8 destination. Integer output follows the selected culture’s grouping, signs and digit shapes. [Integer formatters](/docs/text-numbers.html#integer-formatters-development-after-preview-20) · [GuidFormatter](/docs/text-numbers.html#guidformatter-development-after-preview-20)

SingleFormatter and DoubleFormatter use the same rounding kernel as Single.ToString and Double.ToString. Both can append to a bounded UTF-8 destination, including for grouped numbers and Arabic scientific notation. [Floating-point formatters](/docs/text-numbers.html#floating-point-formatters-development-after-preview-20)

Composite formatting shares the UTF-8 destination across built-in fields. For example,
`String.Format(Culture.HindiIndia, "[{0,-3}] {1:N2}", "👩‍💻", -1234567)` produces
`[👩‍💻  ] -12,34,567.00`. [Composite formatting](/docs/objects.html#composite-formatting-development).

Braced Raven interpolation can format a hole directly. For example, with integer
`item = 7`, `"item=${item:D3}"` produces `item=007`. The current culture supplies the
formatting conventions. [Interpolation writer](/docs/text-numbers.html#interpolationwriter-development).

In development, a tag taking `System.Text.TaggedTemplate` can consume a shared
literal shape and fresh typed substitutions at each call. The shape provides decoded segments and raw source spelling. The tag chooses its
own return type. [Tagged-template sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/interpolation-capture)
