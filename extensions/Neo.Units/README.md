# Neo.Units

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

## Supply unit translations

Full names come from a Neo.Localization `Localizer`. The built-in catalogues are flat JSON files in [resources](resources/). Run `python3 extensions/Neo.Units/generate-catalogues.py` after editing them. The generated library carries the catalogues so the application can format a length from any working directory.

Pass a localizer to `LengthFormatter` or `SpeedFormatter(UnitDisplay.FullName, localizer)` to supply translations. For speed, each pattern describes the whole rate, for example `mile-per-hour.other`, `kilometer-per-hour.other` or `meter-per-second.one`. Speed uses general decimal formatting, so US English displays `Speed(1m)` as `1 meter per second` and `Speed(1.0m)` as `1.0 meters per second`. Keys combine the unit and the plural form, such as `meter.one` and `kilometer.other`. A pattern accepts one optional `{0}` for the formatted number. It can place text on either side or supply the entire label. A missing key falls back to the built-in pattern for the culture passed to `Format`. The same culture controls plural selection and numeric formatting. Unit symbols bypass translation lookup.

```raven
let custom = JsonLocalizerProvider.Create("{\"meter.one\":\"reading {0}!\"}")!
let localized = LengthFormatter(custom)
let full = LengthFormat(LengthUnit.Meters, UnitDisplay.FullName)
Console.WriteLine(localized.Format(Length(1m), full, Culture.Invariant)) // reading 1!
```
