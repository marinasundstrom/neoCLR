# Formatting a length into UTF-8

LengthDemo uses the optional Neo.Units library. It displays 2,400.5 metres as `2,40 km` in Swedish, then shows whole kilometres as `2 kilometres` and `1 kilometre` in British English. The length also displays as `2400.5 m` through its parameterless `ToString()`. A 5 km distance displays as `3.11 mi` at two decimal places. Its `Miles` property retains the conversion at Decimal precision. A speed entered as 36 kilometres per hour displays as `10 m/s` by default. Passing the unit, full-name display and British English culture produces `36.0 kilometres per hour`. A second speed of 96.56064 km/h displays as `60 mph`. The trip example divides 6 km by 10 minutes to get a speed and multiplies that speed by the same duration to recover `6.00 km`.

The numeric-provider example passes `Culture.SwedishSweden.NumberFormat` to `String.Format` and prints `1 234,50 m`.

The sample then derives `numbers.WithGroupSeparator("·")`. Decimal displays `1·234·567,50`. Composite formatting and `LengthFormatter` both display `1·234·567,50 m`. Use `LengthFormat.WithGrouping()` to opt in while retaining the selected unit and precision. An empty number group separator suppresses grouping marks. The original descriptor and currency grouping keep their own separators.

For the same one-mile trip, the Swedish template `Sträcka: {0:km}` prints `Sträcka: 1,609344 km`, and the US English template `Distance: {0:mi}` prints `Distance: 1 mi`. Adding `:name` in the round-trip template prints `Outbound: 1 mile. Round trip: 2 miles.`

The precision example prints `Sträcka: 1,61 km` for one mile with `{0:km:F2}`.
A reading of 1.4 miles prints `About 1 mile` with `{0:mi:name:F0}`.

Swedish composite placeholders print `Sträcka: 2400,5 m, fart: 1,5 m/s`. Plain interpolation of the same quantities prints `2400.5 m, 1.5 m/s`.

The temperature example compares 20 °C and 10 °C. Its Fahrenheit template prints `Cellar: 50 °F. Difference: 18 °F.`

The parsing example reads `1,5 km` using Swedish culture and `36 km/h` using invariant culture. It matches each successful result and prints its default SI reading.

The sample passes a length and a speed to the same `FormatQuantity<T>` function. Its `unit: T::Unit` parameter requires `LengthUnit` for a length and `SpeedUnit` for a speed. The caller supplies the value and display unit directly.

Build the native library bundle with `scripts/build-native-class-library.py --with-units` alongside the usual build arguments. Point `NeoClrBundleRoot` at the SDK containing that library bundle before building LengthDemo.rvnproj. Both length and speed delegate numeric formatting to the same UTF-8 destination. [Formatting contract](../../api-docs/text-numbers.md#composable-utf-8-formatting-development)

The same sample formats a USD price of 1234.5. In en-US it prints `$1,234.50` with the default MoneyFormatter and `USD 1,234.50` with CurrencyDisplay.Code. In sv-SE those become `1 234,50 US$` and `1 234,50 USD`. The spaces in the Swedish output and after the US currency code are nonbreaking.

The Hindi (India) example prints `1,23,45,678.90` and `₹1,23,45,678.90`. Count from the right of the integer part: the first group contains three digits and each preceding full group contains two.

The Egyptian Arabic example formats a debit of 1234.50 as `؜-١٬٢٣٤٫٥٠`. The two currency lines end with the Egyptian pound symbol and the ISO code respectively. Both contain an Arabic Letter Mark before the minus and a Right-to-Left Mark before the first digit. The local symbol includes its own trailing Right-to-Left Mark.

The Swiss French example displays the same amount as `12 345 678,90` and `12 345 678.90 CHF`. The groups use U+202F NARROW NO-BREAK SPACE. The space before CHF is U+00A0 NO-BREAK SPACE.

The name example prints `山田花子` for native display and the supplied `Hanako Yamada` for international display. With no preferred international spelling, it prints the original family and given names together, as in `佐藤明`.

For the common name template, PersonNameFormatter prints `Ana María García López` and the mononym `Ayu`. The Japanese-to-PersonName projection retains the original given and family fields and the supplied international spelling, so the common formatter prints `Hanako Yamada`.

For one day, two hours, three minutes, four seconds and 120 milliseconds, DurationFormatter prints `1.02:03:04.1200000` with c, `1:2:03:04,12` with Swedish g, and `1:02:03:04,1200000` with Swedish G.

The UTC offset example formats 19,800 seconds as `+05:30` and minus one second as `-00:00:01`. The output uses ASCII even with the Egyptian Arabic culture and round-trips through TimeOffset.Parse.

InstantFormatter converts `2024-02-29T23:59:58.1234567-05:30:15` to `2024-03-01T05:30:13.1234567Z`. The output retains all seven fractional digits across the day boundary.

At the end of daylight saving time in Stockholm, two instants display as the same local clock time. ZonedDateTimeFormatter prints `2024-10-27T02:30:00.1234567+02:00` and `2024-10-27T02:30:00.1234567+01:00`. The sample parses each string with the original Stockholm zone and checks that it recovers the original occurrence.

The civil appointment prints as `2/29/2024 1:04:05.0000001 PM` in US English and `2024-02-29 13:04:05,0000001` in Swedish. The invariant O form is `2024-02-29T13:04:05.0000001`. Each describes the same local fields at 100 ns precision. The sample also parses the Swiss French `2024-02-29T13:04:05,0000001` and Egyptian Arabic `٢٠٢٤-٠٢-٢٩T١٣:٠٤:٠٥٫٠٠٠٠٠٠١` displays and checks the recovered appointment.

The Egyptian Arabic date example prints `٢٠٢٤-٠٢-٢٩` and parses it back to leap day. DateFormatter displays September 16, 2023 as `9/16/2023` in US English and `16/09/2023` in UK English. Selecting the Hebrew calendar with the Hebrew (Israel) culture displays the same day as `א׳ תשרי ה׳תשפ״ד`.

TimeOfDayFormatter displays the appointment time as `1:04 PM` with the US short clock and `13:04:05,0000001` with Swedish general formatting. Egyptian Arabic general formatting uses Arabic-Indic clock digits. The sample reads both `١٣:٠٤:٠٥٫٠٠٠٠٠٠١` and `13:04:05.0000001` with that culture and checks for the same tick. The invariant `O` format keeps the single fractional tick as `13:04:05.0000001`.

DateTimeFormatter accepts both the civil appointment and the two Stockholm occurrences. With Swedish general formatting the repeated clock reads `2024-10-27 02:30:00,1234567 +02:00` and `2024-10-27 02:30:00,1234567 +01:00`. The civil appointment has no offset suffix.

The primitive examples use GuidFormatter for the compact 32-digit form and Int32Formatter and DoubleFormatter for Indian grouping. With Hindi (India) N2, the integer prints `-12,34,567.00` and the double prints `-12,34,567.50`.

The composite example prints `[👩‍💻  ] -12,34,567.00`. The emoji occupies one grapheme in a three-grapheme field, and the number uses Hindi (India) grouping.

With a matching development Raven compiler, the interpolated example prints
`[👩‍💻  ] item=007`. Use a plain hole for ordinary display, a colon for a format,
and a comma for alignment. Use culture-first String.Format when a caller must
choose the culture explicitly.

The date pattern `dddd d MMMM yyyy` displays September 16, 2023 as `lördag 16 september 2023` in Swedish.
