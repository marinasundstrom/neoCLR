# Capture once and render in two cultures

Both samples capture `"Readings ${meter.Next():N2} / ${meter.Next():N2}"`.
The two calls to `Next()` run left to right at capture time and return 1 and 2.
Each render applies `N2` to those same values using the supplied culture.

| Operation | .NET | neoCLR |
| --- | --- | --- |
| Capture type | `System.FormattableString` | `System.Text.InterpolatedText` |
| Render with invariant culture | `message.ToString(CultureInfo.InvariantCulture)` | `message.Render(Culture.Invariant)` |
| Render in Swedish | `message.ToString(CultureInfo.GetCultureInfo("sv-SE"))` | `message.Render(Culture.SwedishSweden)` |

[Runnable .NET sample](https://github.com/marinasundstrom/raven/blob/main/samples/strings/string-interpolation-capture.rav) · [Runnable neoCLR sample](Main.rvn)

Run the neoCLR project with a development Raven compiler that includes native emission.
Set `NeoClrBundleRoot` to the matching development bundle and run from this directory.

```sh
rvnc neoclr --project InterpolationCapture.rvnproj --run "$(command -v neoclr)" --execution interpreter
```

Use `--execution jit` for the JIT. Both targets print the same four lines.

```text
After capture: 2 reads
Readings 1.00 / 2.00
Readings 1,00 / 2,00
After rendering twice: 2 reads
```
