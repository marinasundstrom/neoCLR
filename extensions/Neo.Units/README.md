# Neo.Units

Neo.Units draws inspiration from [UnitsNet](https://github.com/angularsen/UnitsNet) for modeling measurements as typed quantities. Its public API follows Raven conventions. For example, dividing a length by a duration gives a speed whose type Raven infers from the operands. A positional record struct keeps equality tied to the stored SI quantity even when the caller uses a different unit for display.

`Length` stores decimal metres, and `Speed` stores decimal metres per second. Convert a speed with `Speed.FromKilometersPerHour(value)` and read `MetersPerSecond`, `KilometersPerHour` or `MilesPerHour`. Use `Speed.FromMilesPerHour(value)` for a reading already in mph. One international mile per hour is exactly 0.44704 metres per second. Conversions follow Decimal precision, including rounding when a quotient has a repeating decimal expansion.

Call `ToString()` for an invariant SI reading in metres or metres per second. It preserves the stored decimal scale, including trailing zeros. Pass a unit, display style and culture for localized output. The packaged translations are available without configuration.

```raven
let speed = Speed.FromKilometersPerHour(36m)
Console.WriteLine(speed.ToString()) // 10 m/s
Console.WriteLine(speed.ToString(SpeedUnit.KilometersPerHour, UnitDisplay.FullName, Culture.EnglishUnitedKingdom)) // 36.0 kilometres per hour
```

Construct distances in kilometres with `Length.FromKilometers` or in international miles with `Length.FromMiles`. One mile is exactly 1,609.344 metres. Factory inputs must convert to a representable Decimal metre value. Read `distance.Miles` for arithmetic at Decimal precision. For a two-place display, the sample converts 5 km as follows:

```raven
let distance = Length.FromKilometers(5m)
let miles = LengthFormat.Create(LengthUnit.Miles, UnitDisplay.Symbol, 2)!
Console.WriteLine(LengthFormatter().Format(distance, miles, Culture.Invariant)) // 3.11 mi
```

Use `LengthFormat` to choose metres, kilometres or miles and a symbol or full name. The constructor displays whole units. `LengthFormat.Create` accepts 0–28 fractional places. Formatting preserves the original quantity. Symbols use a space followed by `m`, `km`, `mi`, `m/s`, `km/h` or `mph`.

Full length and speed names follow the built-in culture and the displayed quantity. For example, US English distinguishes `1 meter`, `1.0 meters`, and `2 meters`. In Swedish the same word serves for singular and plural. The invariant culture uses US English names. The length patterns and plural categories are based on [Unicode CLDR unit data](https://github.com/unicode-org/cldr-json/tree/main/cldr-json/cldr-units-full/main) and [cardinal plural rules](https://github.com/unicode-org/cldr-json/blob/main/cldr-json/cldr-core/supplemental/plurals.json).

Build a native library bundle with `--with-units`. Both formatter implementations use the culture and UTF-8 destination supplied by the caller. [Runnable example](../../samples/formatting/)

## Calculate speed and distance

Divide a length by a duration to obtain average speed. Multiply a speed by a duration to recover a length. Raven infers both result types.

```raven
let tripTime = Duration.Parse("00:10:00")!
let average = Length.FromKilometers(6m) / tripTime
let travelled = average * tripTime
```

This trip averages 10 metres per second and covers 6 kilometres. The operators use all signed 100 ns ticks. Multiplication by a zero duration returns zero metres. Division by a zero duration panics with `Decimal division by zero`, matching decimal arithmetic. Check `duration.Ticks` first when zero is an expected input. Other results follow Decimal precision and overflow rules.

The [negative compiler fixture](fixtures/InvalidAddition/Main.rvn) attempts `Length + Duration`. Raven reports `RAV0024` at the addition. Run the separate `UnitsChecks` executable with the guest argument `divide-by-zero` to exercise the panic and its nonzero exit status.

## Apply a rate to a quantity

A `Rate<N, D>` retains the original `Numerator` and nonzero `Denominator`.
Multiplying by a quantity of type `D` gives a result of type `N`.
Import `Neo.Units.*` to construct the supported pairs by division:

```raven
let hourly = Money(10m, Currency.USD) / Duration.OneHour
let charge = hourly * Duration.FromMinutes(90) // 15 USD

let perKilo = Money(80m, Currency.SEK) / Mass(1m)
let price = perKilo * Mass.FromGrams(250m) // 20 SEK

let weeklyChange = Mass.FromPounds(-2m) / Duration.FromHours(168)
let change = weeklyChange * Duration.FromHours(84) // -1 pound
```

The same calculation uses exact decimal magnitudes in a consistent unit on each
side. For money it preserves the currency; for mass it reconstructs a mass in
kilograms. The time basis uses elapsed ticks. Computing from the original terms
avoids rounding a rate to a one-unit price before use. Intermediate products
and the result must fit Decimal. A zero denominator is invalid.

For `20 SEK/30 min`, `rate.ToString(Duration.OneHour, Culture.Invariant)` displays
`40 SEK/h`. A different display basis leaves the quote intact. Use
`rate * Duration.OneHour` for the hourly amount. The [JSON sample](../../samples/money-per-duration)
serializes the numerator and denominator of a `Rate<Money, Duration>`.

### Which combinations are supported?

| Numerator | Denominator | Applying the rate returns |
| --- | --- | --- |
| Money | Mass | Money in the original currency |
| Money | Duration | Money in the original currency |
| Mass change | Duration | A signed mass change |

The division operators define the supported pairs. For example, a price per
kilogram accepts grams or pounds through `Mass`, but applying it to a duration
is a compile-time error. A temperature reading in Celsius has an arbitrary
zero and cannot be used as a proportional pricing basis. Dividing one duration by another would describe a dimensionless fraction; the library reserves that pair. Unit selectors follow the same operator rules. For example, money divided by `LengthUnit.Meters` is a compile-time error. The
[negative fixture](fixtures/InvalidRate/Main.rvn) checks these cases.
`Length / Duration` continues to return `Speed`.

A zero numerator or zero applied quantity is valid. A zero denominator cannot
define a rate. A default-initialized rate struct has no valid basis; applying or
formatting it faults. Signed numerator and denominator values support changes and
reversals. Application rules such as positive parcel weight remain with the
caller. The [shipping sample](../../samples/web/shipping) uses the per-mass
price for its tariff lookup, parcel total and per-kilogram breakdown.

The [operator import checks](fixtures/MoneyPerDurationImports/verify.py) compile
consumers with each provider separately and with both import orders. If another
imported provider defines the same division, Raven reports RAV0121. Run
`python3 extensions/Neo.Units/fixtures/MoneyPerDurationImports/verify.py SDK RVNC_DLL`
against an SDK containing the rebuilt Neo.Units assembly.

## Supply unit translations

Full names come from a Neo.Localization `Localizer`. The built-in catalogues are flat JSON files in [resources](resources/). Run `python3 extensions/Neo.Units/generate-catalogues.py` after editing them. The generated library carries the catalogues so the application can format a length from any working directory.

Pass a localizer to `LengthFormatter` or `SpeedFormatter(UnitDisplay.FullName, localizer)` to supply translations. For speed, each pattern describes the whole rate, for example `mile-per-hour.other`, `kilometer-per-hour.other` or `meter-per-second.one`. Speed uses general decimal formatting, so US English displays `Speed(1m)` as `1 meter per second` and `Speed(1.0m)` as `1.0 meters per second`. Keys combine the unit and the plural form, such as `meter.one` and `kilometer.other`. A pattern accepts one optional `{0}` for the formatted number. It can place text on either side or supply the entire label. A missing key falls back to the built-in pattern for the culture passed to `Format`. The same culture controls plural selection and numeric formatting. Unit symbols bypass translation lookup.

```raven
let custom = JsonLocalizerProvider.Create("{\"meter.one\":\"reading {0}!\"}")!
let localized = LengthFormatter(custom)
let full = LengthFormat(LengthUnit.Meters, UnitDisplay.FullName)
Console.WriteLine(localized.Format(Length(1m), full, Culture.Invariant)) // reading 1!
```

## Use quantities in translated text

Pass the quantity directly to the localizer. For a Swedish resource
`"Trip": "Sträcka: {0}, fart: {1}"`, the expression
`resources["Trip", Length(2.50m), Speed(1.5m)]` produces
`Sträcka: 2,50 m, fart: 1,5 m/s`. Both values implement `System.Formattable`.
An empty format or `G`/`g` uses the supplied culture with the SI symbol.
To select a display unit in the translation itself, use a case-sensitive unit
symbol after the colon. Length accepts `m`, `km` and `mi`. Speed accepts
`m/s`, `km/h` and `mph`. For the same one-mile trip, the Swedish resource
`Sträcka: {0:km}` displays `Sträcka: 1,609344 km` and the US English resource
`Distance: {0:mi}` displays `Distance: 1 mi`. Append `:name` to any of these symbols to request the localized full name.
For example, the US English template `Distance: {0:mi:name}` gives
`Distance: 1 mile` or `Distance: 2 miles` according to the displayed value.
The same suffix works for compound units such as `{0:km/h:name}`.
Append `:F0` through `:F28` after the unit or its `:name` suffix to set the
number of fractional digits. Conversion happens before rounding. English
`{0:mi:name:F0}` displays 1.4 miles as `1 mile`, while `{0:mi:name:F2}`
displays one mile as `1.00 miles`. Plural selection uses the rounded quantity
and its visible fractional digits. Omit the precision to keep the usual display.

The typed overload uses `UnitDisplay.FullName` for the same display.
Plain interpolation uses the invariant parameterless display.

### Format a parcel mass

`Neo.Units.Mass` stores decimal kilograms and converts to grams and international pounds. It binds `Quantity.Unit` to `MassUnit` and implements
`System.Formattable`. The [shipping-label sample](../../samples/shipping-labels/) passes a single value to Swedish and US English
resources, which choose kilograms and pounds respectively.

### Convention for additional quantities

Each quantity owns its symbol vocabulary. When adding a unit, use the same
case-sensitive symbol for parsing, placeholders and symbol display. Route the
placeholder through the quantity’s typed conversion and formatting code so both
paths agree on precision. An application-defined quantity can follow this
convention by implementing `System.Formattable`. The localizer only supplies the
format string and culture.

## Compare temperatures

Create an absolute reading with `Temperature.FromKelvin`, `FromCelsius` or
`FromFahrenheit`. Each returns a `Result`. A reading below absolute zero
returns `BelowAbsoluteZeroError` with the supplied value and scale. A Celsius
reading too large to store in decimal kelvins returns `TemperatureOverflowError`.

Subtracting two temperatures gives a signed `TemperatureDelta`. For example,
20 °C minus 10 °C gives a difference of 10 K or 18 °F. The 10 °C reading
itself is 50 °F. Both types expose `Kelvin`, `Celsius` and `Fahrenheit`,
use kelvins for default display, and accept `K`, `°C` and `°F` in translated
placeholders with the usual `:name` and precision suffixes. Conversions use
Decimal precision and require the displayed result to be representable.

## Parse a reading

Pass the culture used for the number. `Length.Parse("1,5 km", Culture.SwedishSweden)`
returns a length of 1500 metres. `Speed.Parse("36 km/h", Culture.Invariant)`
returns a speed of 10 metres per second. The accepted symbols are `m`, `km`, `mi`, `nm`, `cm`, `ft`
for length and `m/s`, `km/h`, `mph` for speed. Symbols are case-sensitive.
A space between the number and symbol is optional.

Both methods return a `Result`. Match `Ok` to use the quantity or propagate with
`?`. An unrecognized symbol gives `UnsupportedUnit(symbol)`. An omitted symbol
is reported as an empty string. With a recognized symbol, an invalid localized
number gives `InvalidNumber(NumberParseError.InvalidFormat)`. Numeric overflow,
including conversion to the stored SI quantity, gives
`InvalidNumber(NumberParseError.Overflow)`.

## Discover units through a quantity

Use `T.Info` in a generic function constrained by `where T: Neo.Units.Quantity`. The selector type stays specific to the quantity. Mass and length supply descriptors through this property and through their concrete static `Info` properties. Other quantity implementations can return `null` until a catalogue is available. Implementers of `Quantity` now need to supply this accessor.

## Format a quantity in its own unit

`Quantity` associates each implementing type with its own `Unit`. A generic
caller can use the existing localized display operation and let Raven infer
the unit type from the quantity.

```raven
func FormatQuantity<T>(value: T, unit: T::Unit, culture: Culture) -> string where T: Neo.Units.Quantity {
    return value.ToString(unit, UnitDisplay.FullName, culture)
}
```

With British English, passing `Length.FromMiles(1m)` and `LengthUnit.Miles`
returns `1 mile`. Passing `Speed(1m)` and `SpeedUnit.MetersPerSecond` returns
`1 metre per second`. The [consumer checks](tests/Main.rvn) use a compiled
Neo.Units library. The [negative fixture](fixtures/MismatchedUnits/Main.rvn)
swaps the two unit enums and produces RAV0481 at each call. The length call expects `LengthUnit`
for `Length::Unit` and receives `SpeedUnit`. The speed call expects `SpeedUnit`
for `Speed::Unit` and receives `LengthUnit`.

Mass full names use the packaged CLDR 48 long forms for grams, kilograms and pounds. The formatter converts and rounds before selecting the plural category. [CLDR unit data](https://github.com/unicode-org/cldr-json/tree/48.0.0/cldr-json/cldr-units-full)
