# Units of measurement with Neo Units

Neo Units represents measurements as typed values. A calculation can change the quantity type, and the same result can be displayed in different units.

## Calculate a speed

```raven
let tripTime = Duration.Parse("00:10:00")!
let average = Length.FromKilometers(6m) / tripTime
let travelled = average * tripTime
Console.WriteLine(average.ToString(SpeedUnit.KilometersPerHour, UnitDisplay.Symbol, Culture.Invariant))
```

Six kilometres in ten minutes gives a speed of 36 km/h. Multiplying by the trip duration recovers the original distance. [Run the formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

## Calculate a price from a rate

Just as speed times duration gives a distance, a monetary rate times duration gives a price. In the development API, a quote of 20 SEK for 30 minutes displays as `20 SEK/30 min`. The same quote displays as `40 SEK/h` over one hour or `80 SEK/2 h` over two hours. The sample writes the quote to JSON, reads it back and applies it to 45 minutes. The resulting price is 30 SEK.

```raven
{{MONEY_PER_DURATION}}
```

Use `Money(10m, Currency.USD) / Duration.OneHour` for an hourly quote. Multiply by `Duration.OneHour` to compare hourly amounts. A quote retains its original terms for equality and JSON. [Rate API](/docs/api/Neo/Units/Rate%602/) · [Runnable price sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/money-per-duration)

For a rate per single unit, use the unit selector directly. For a quantity on its own, use `Length.One(unit)` or `Mass.One(unit)`.

```raven
let hourly = Money(10m, Currency.USD) / TimeUnit.Hours
let tariff = Money(48m, Currency.SEK) / MassUnit.Kilograms
let price = tariff * Mass.FromGrams(250m) // 12 SEK
let perPound = tariff.ToString(MassUnit.Pounds, Culture.Invariant) // 21.77243376 SEK/lb
let speed = Length.One(LengthUnit.Miles) / TimeUnit.Hours
```

A unit picker can enumerate `Mass.Info.Units`. The quantity descriptor gives the name `Mass` and the base unit `MassUnit.Kilograms`. Each entry gives its typed selector, symbol, base unit and conversion factor. For grams, `BaseUnit` is `MassUnit.Kilograms` and `BaseUnitsPerUnit` is `0.001m`. The shipping sample offers kilograms and pounds from that list and displays the tariff per selected unit. At 48 SEK per kilogram, a 2.5 kg parcel costs 120 SEK. The same rate type also models a change in mass: losing two pounds per week gives a one-pound loss over half a week. [Shipping sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/shipping)


## Choose a display unit

`Length.Info.Units` describes metres, kilometres, international miles, nanometres, centimetres and international feet. For example, `Length.Parse("500 nm", Culture.Invariant)` reads 0.0000005 metres, and one international foot is exactly 0.3048 metres.

Use `QuantityInfo<TUnit>.Convert(value, source, target)` to convert a decimal amount. For example, `Mass.Info.Convert(907.18474m, MassUnit.Grams, MassUnit.Pounds)` returns `2m`. Reversing the selectors converts pounds to grams. Length uses the same operation: `Length.Info.Convert(2.5m, LengthUnit.Feet, LengthUnit.Centimeters)` returns `76.2m`.

Generic code can read `Quantity.Info` through the interface. Mass and length provide catalogues. Speed, temperature and temperature differences currently return `null`.

```raven
func Discover<T>() -> QuantityInfo<T::Unit>? where T: Neo.Units.Quantity => T.Info
```

```raven
func FormatQuantity<T>(value: T, unit: T::Unit, culture: Culture) -> string where T: Neo.Units.Quantity {
    return value.ToString(unit, UnitDisplay.FullName, culture)
}

let speed = Speed.FromKilometersPerHour(36m)
Console.WriteLine(speed.ToString())
Console.WriteLine(FormatQuantity(speed, SpeedUnit.KilometersPerHour, Culture.EnglishUnitedKingdom))
```

The helper accepts any quantity implementing the contract. Its associated unit type requires a `SpeedUnit` for a speed and a `LengthUnit` for a length. The two lines print `10 m/s` and `36.0 kilometres per hour`. For a road speed, `Speed.FromKilometersPerHour(96.56064m)` displays as `60 mph` with `SpeedUnit.MilesPerHour`, or `60 miles per hour` with British English full names. Length and Speed are record structs. Equality uses the stored SI quantity, so 36 km/h compares equal to 10 m/s. A length follows the same convention: `Length(2.50m).ToString()` prints `2.50 m`. [Neo.Units API](/docs/api/Neo/Units/) · [Formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

## Choose units in a translation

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
decimal point. [Neo Units formatting examples](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

### Compare a reading and a temperature change

Subtract two `Temperature` readings to get a signed `TemperatureDelta`.
For a room at 20 °C and a cellar at 10 °C, the Fahrenheit placeholder
`{0:°F:F0}` displays the cellar as `50 °F` and the difference as `18 °F`.
The difference uses only the scale factor. [Formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

### Print shipping labels in kilograms and pounds

The shipping-label sample uses [Mass](/docs/api/Neo/Units/Mass/) from the `Neo.Units` module. It reads 1250 grams and passes
the quantity to two translations of the same key. Swedish prints
`Paketets vikt: 1,25 kilogram`. US English prints `Shipping weight: 2.8 pounds`.
The resource chooses the unit and precision. The app registers a JSON converter
for storage and transport. A shipment received in grams is written as
`{"Weight":{"value":1.25,"unit":"kg"}}` in either culture. The sample registers an XML converter for root masses and annotates the shipment’s weight property with the same converter. It writes the mass as `<mass unit="kg">1.25</mass>` or as a shipment’s namespaced weight element. [Shipping-label sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/shipping-labels)

## Read a quantity

`Length.Parse("1,5 km", Culture.SwedishSweden)` reads a decimal comma and
returns 1500 metres. `Speed.Parse("36 km/h", Culture.Invariant)` returns
10 metres per second. Match the result to distinguish an invalid number
from an unsupported unit symbol. [Neo.Units API](/docs/api/Neo/Units/)
