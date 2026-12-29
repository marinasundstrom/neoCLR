# Print shipping labels with Neo.Units.Mass

The shipping app reads one parcel mass and passes it to the same resource key in
two catalogues. Swedish selects kilograms with two decimal places. US English
selects pounds with one decimal place and a full name.

```raven
let options = JsonSerializerOptions()
options.Converters.Add(MassJsonConverter())!
let shipment = JsonSerializer.Deserialize<Shipment>("{\"Weight\":{\"value\":1250,\"unit\":\"g\"}}", options)!
let weight = shipment.Weight
Console.WriteLine(swedish["ParcelMass", weight])
Console.WriteLine(english["ParcelMass", weight])
```

| Catalogue | Template | Output |
|---|---|---|
| Swedish | `Paketets vikt: {0:kg:name:F2}` | `Paketets vikt: 1,25 kilogram` |
| US English | `Shipping weight: {0:lb:name:F1}` | `Shipping weight: 2.8 pounds` |

## Send a shipment as JSON

The sample first prints the shipment in kilograms:

```json
{"Weight":{"value":1.25,"unit":"kg"}}
```

[MassJsonConverter](ShippingLabels/Shipment.rvn) belongs to the application.
Register it on the serializer options before their first use. Both lowercase
properties are required, in either order. The unit is a case-sensitive
`kg`, `g` or `lb`. Numeric input can use decimal or exponent notation.
The magnitude and its conversion to stored kilograms must be exactly
representable as Decimal. A missing field, wrong JSON type, unknown unit or
out-of-range number returns a mapping failure. The JSON parser rejects
duplicate fields. Extra properties are skipped.

Output always includes a JSON number and `"unit":"kg"`, including for zero.
The converter reads and writes number text directly. Display culture, label
rounding and the caller’s original unit do not participate in serialization.

## Send a shipment as XML

The sample opts in by registering the mass converter on the options it passes to the serializer.

```raven
let xml = XmlSerializerOptions()
xml.Converters.Add<Mass>("mass", MassXmlConverter())!
let mass = XmlSerializer.Deserialize<Mass>("<mass unit='g'>1250</mass>", xml)!
let shipment = XmlSerializer.Deserialize<Shipment>("<shipment xmlns='urn:shipping'><weight unit='lb'>1</weight></shipment>", xml)!
```

`XmlSerializer.Serialize(mass, xml)` produces `<mass unit="kg">1.25</mass>`.
`XmlSerializer.Serialize(shipment, xml)` writes the weight as 0.45359237 kg. Both shipment elements belong to `urn:shipping`; the `unit` attribute is unqualified. Readers can use a default namespace or a prefix for the same URI.

The sample owns `Shipment` and annotates its `Weight` property with
`[XmlConverterAttribute(typeof(MassXmlConverter))]`. It therefore round-trips
a shipment with plain `XmlSerializer.Serialize(shipment)`. The annotation
takes precedence over a registration for that property. Register a converter
on options when you cannot edit the model, need a contract for a particular
integration, or serialize a root mass.

The [converter](ShippingLabels/ShipmentXml.rvn) reads a case-sensitive `kg`, `g` or `lb` symbol and signed fixed-point decimal text with a period. It writes invariant kilograms. JSON and XML share exact magnitude and unit conversion. An unknown symbol survives as `QuantityParseError.UnsupportedUnit(symbol)` inside `XmlConverterReadError.InvalidValue`, including for a nested weight. Unrepresentable values fail before a shipment is returned.

## Run it

Set `NeoClrBundleRoot` to an absolute development SDK path with Neo.Units
included (`--with-units`). Put the matching `rvnc` and `neoclr` executables on
your path, or set `RVNC` and `NEOCLR` to their paths. From this folder, run
`./run.sh interpreter` or `./run.sh jit`. The script compiles the app against the SDK, checks XML and JSON round trips and invalid inputs, and prints both shipment representations and both labels. The JIT run uses Python 3 to resolve the shipment DTO’s reflection roots against the freshly built assembly.

## Use the library

[Mass](../../extensions/Neo.Units/src/Neo.Units/Neo/Units/Mass.rvn) is a Neo.Units record struct storing signed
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
