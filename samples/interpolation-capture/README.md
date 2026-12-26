# Capture once and render in two cultures

Both samples capture `"Readings ${meter.Next():N2} / ${meter.Next():N2} $unit"`.
The two calls to `Next()` run left to right at capture time and return 1 and 2.
Before rendering, both samples sum the captured integers to get 3. On .NET,
`$unit` occupies position `{2}` in the composite format. On neoCLR, the field
retains the identifier `unit` alongside its value `kPa`.
On neoCLR, `import System.Text.*` brings the rendering extensions into scope.
The tagged-template consumer imports just the capture and part types.
Each render applies `N2` to those same values using the supplied culture.

| Operation | .NET | neoCLR |
| --- | --- | --- |
| Capture type | `System.FormattableString` | `System.Text.InterpolatedText` |
| Inspect captured data | `Format` and `GetArguments()` | `Parts` and the `InterpolationPart.Field` pattern |
| Render with invariant culture | `message.ToString(CultureInfo.InvariantCulture)` | `message.Render(Culture.Invariant)` |
| Render in Swedish | `message.ToString(CultureInfo.GetCultureInfo("sv-SE"))` | `message.Render(Culture.SwedishSweden)` |

[Runnable .NET sample](https://github.com/marinasundstrom/raven/blob/main/samples/strings/string-interpolation-capture.rav) · [Runnable neoCLR sample](Main.rvn)

Run the neoCLR project with a development Raven compiler that includes native emission.
Set `NeoClrBundleRoot` to the matching development bundle and run from this directory.

```sh
rvnc neoclr --project InterpolationCapture.rvnproj --run "$(command -v neoclr)" --execution interpreter
```

Use `--execution jit` for the JIT. Both neoCLR engines print the following output.

```text
After capture: 2 reads
Named field: unit=kPa
Sum before rendering: 3
Readings 1.00 / 2.00 kPa
Readings 1,00 / 2,00 kPa
After rendering twice: 2 reads
```

The .NET sample prints `Composite format: Readings {0:N2} / {1:N2} {2}` on the second line.

The neoCLR sample also checks `capture.TryRender(Culture.SwedishSweden, writer)`
at every capacity from a one-byte prefix to an exact fit. The capture combines
a multibyte label, left and right alignment, a localized number and a null
field. A successful write leaves the UTF-8 bytes ready to consume. A failed
write preserves the prefix. [Writer checks](WriterChecks.rvn)

## Consume a template as data

`SplitTemplate("${reading}${unit} = ${reading:N2}")` returns the literal segments
`["", "", " = ", ""]` and the values `[42, "kPa", 42]`. The consumer reads the
original integer even on the field carrying `N2`. This is an ordinary Raven
function with an `InterpolatedText` parameter and an application-defined return
type. [Tagged-template sample](TaggedTemplate.rvn)

### Reuse the literal segments

```raven
let site = ReadingTemplate()
let meter = Meter()
let first = site.Evaluate(meter, "kPa")
let second = site.Evaluate(meter, "Pa")
```

Both results reference the same `Shape.Segments` list, including the empty
segments around adjacent and boundary holes. The first call retains
`[1, "kPa", 2]` and the second retains `[3, "Pa", 4]`. The sample checks
reference identity, runtime types, and the meter's read count.

`ReadingTemplate` declares its literal segments once and evaluates the three
substitutions on each call. This models compiler hoisting in ordinary Raven.
`SplitTemplate` shows how a consumer of an existing interpolation can derive
the same shape from `Parts`. These types belong to the sample.
