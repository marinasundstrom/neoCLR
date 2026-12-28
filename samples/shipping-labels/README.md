# Print shipping labels with an application-defined quantity

The shipping app reads one parcel mass and passes it to the same resource key in
two catalogues. Swedish selects kilograms with two decimal places. US English
selects pounds with one decimal place and a full name.

```raven
let weight = Mass.Parse("1250 g", Culture.Invariant)!
Console.WriteLine(swedish["ParcelMass", weight])
Console.WriteLine(english["ParcelMass", weight])
```

| Catalogue | Template | Output |
|---|---|---|
| Swedish | `Paketets vikt: {0:kg:F2}` | `Paketets vikt: 1,25 kg` |
| US English | `Shipping weight: {0:lb:name:F1}` | `Shipping weight: 2.8 pounds` |

## Run it

Set `NeoClrBundleRoot` to an absolute development SDK path with Neo.Units
included (`--with-units`). Put the matching `rvnc` and `neoclr` executables on
your path, or set `RVNC` and `NEOCLR` to their paths. From this folder, run
`./run.sh interpreter` or `./run.sh jit`. The script compiles the library and
app separately and checks the public contracts before printing both labels.

## Use the library

[Parcel.Units](Parcel.Units/Mass.rvn) defines a record struct storing signed
decimal kilograms. Construct it with `Mass(kilograms)`, `Mass.FromGrams(value)`
or `Mass.FromPounds(value)`. Read `Kilograms`, `Grams` or `Pounds` to convert.
One international pound is exactly 0.45359237 kg. Arithmetic follows Decimal
precision and requires the converted amount to be representable.

`Mass.Parse(text, culture)` accepts `kg`, `g` and `lb`. It returns
`Result<Mass, QuantityParseError>` with the numeric cause or the unsupported
symbol. Its associated `Quantity.Unit` is `MassUnit`, so a generic function can
accept `T::Unit` and call the typed display method across the assembly boundary.

`System.Formattable` lets translated placeholders select a unit, an optional
`:name` and a final precision from `:F0` to `:F28`. The library owns its symbols
and English and Swedish names. Other cultures use English names with their own
numeric conventions. Whole and fractional names use the displayed precision
after conversion and rounding. Parameterless display uses invariant kilograms.
