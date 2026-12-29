# Capture once and render in two cultures

Both samples capture `"Readings ${meter.Next():N2} / ${meter.Next():N2} $unit"`.
The two calls to `Next()` run left to right at capture time and return 1 and 2.
Before rendering, both samples sum the captured integers to get 3. On .NET,
`$unit` occupies position `{2}` in the composite format. On neoCLR, the field
retains the identifier `unit` alongside its value `kPa`.
On neoCLR, `import System.Text.*` brings the rendering extensions into scope.
The tagged-template consumer imports `System.Text.TaggedTemplate`.
Each render applies `N2` to those same values using the supplied culture.

| Operation | .NET | neoCLR |
| --- | --- | --- |
| Capture type | `System.FormattableString` | `System.Text.FormattableText` |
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
Date: 16.09.2023
Date: א׳ תשרי ה׳תשפ״ד
```

The two date lines render one captured date with two calendars. Both descriptors use Hebrew (Israel) conventions. The `d` on the hole requests date formatting at render time.

```raven
let date = Date.Create(2023, 9, 16)!
let appointment: FormattableText = "Date: ${date:d}"
let gregorian = Culture.HebrewIsrael.DateTimeFormat
let hebrew = gregorian.WithCalendar(Calendar.Hebrew)
Console.WriteLine(appointment.Render(gregorian))
Console.WriteLine(appointment.Render(hebrew))
```

The .NET sample prints `Composite format: Readings {0:N2} / {1:N2} {2}` on the second line.

The neoCLR sample also checks `capture.TryRender(Culture.SwedishSweden, writer)`
at every capacity from a one-byte prefix to an exact fit. The capture combines
a multibyte label, left and right alignment, a localized number and a null
field. A successful write leaves the UTF-8 bytes ready to consume. A failed
write preserves the prefix. [Writer checks](WriterChecks.rvn)

## Use an interpolation as tag input

```raven
func ReadTemplate(template: TaggedTemplate) -> TaggedTemplate => template

func Reading(meter: Meter, unit: string) -> TaggedTemplate =>
    ReadTemplate("${meter.Next()}${unit} = ${meter.Next():N2}")
```

The parameter type selects capture. Raven hoists the decoded literal segments
`["", "", " = ", ""]` into one frozen shape for this source site. Each call
evaluates its substitutions once in source order. Two calls retain
`[1, "kPa", 2]` and `[3, "Pa", 4]` independently. The final field still
supplies an integer to the tag. A second site with identical text has its
own shape. A generic site called with an integer and a string shares one
shape across both type arguments. The sample checks identity and values on
each engine.
[Tagged-template sample](TaggedTemplate.rvn)

### Inspect escape spelling

In the sample, the tag receives this expression.

```raven
let shape = ReadTemplate("\u0041\t${n}\n\\").Shape
```

| Index | `Segments` | `RawSegments` |
| --- | --- | --- |
| 0 | `A` followed by a tab | The eight characters `\u0041\t` |
| 1 | A newline followed by a backslash | The four characters `\n\\` |

Both lists have one more entry than there are holes. For a triple-quoted
template, raw entries include the source line endings and indentation, even
when trimming leaves the corresponding decoded entry empty.
