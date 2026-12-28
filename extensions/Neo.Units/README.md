# Neo.Units

`Length` stores decimal metres, and `Speed` stores decimal metres per second. Convert a speed with `Speed.FromKilometersPerHour(value)` and read either `MetersPerSecond` or `KilometersPerHour`. Conversions follow Decimal precision, including rounding when a quotient has a repeating decimal expansion.

Use `LengthFormat` to choose metres or kilometres and a symbol or full name. The constructor displays whole units. `LengthFormat.Create` accepts 0–28 fractional places. Formatting preserves the original quantity. Symbols use a space followed by `m`, `km`, `m/s` or `km/h`.

Full length names follow the built-in culture and the displayed quantity. For example, US English distinguishes `1 meter`, `1.0 meters`, and `2 meters`. In Swedish the same word serves for singular and plural. The invariant culture uses US English names. The length patterns and plural categories are based on [Unicode CLDR unit data](https://github.com/unicode-org/cldr-json/tree/main/cldr-json/cldr-units-full/main) and [cardinal plural rules](https://github.com/unicode-org/cldr-json/blob/main/cldr-json/cldr-core/supplemental/plurals.json).

Build a native library bundle with `--with-units`. Both formatter implementations use the culture and UTF-8 destination supplied by the caller. [Runnable example](../../samples/formatting/)
