# First composable formatting API slice

Development design, 2026-12-26. The [Raven experiment](../experiments/composable-formatters/#checked-bulk-utf-8-copy) qualifies a shared UTF-8 destination and explicit formatter composition on the interpreter and macOS ARM64 JIT. The public contracts below are implemented in System.Runtime. The [Length sample](../../samples/formatting/) exercises nested writes and explicit culture.

## Consumer contract

An application creates a writer over caller-owned byte storage. A formatter receives a value, validated options, an explicit Culture and the writer. Multiple writes append to the committed prefix. A caller can use the bytes directly or decode just the committed prefix when it needs a string.

```raven
let writer = FormatWriter(buffer)
if writer.TryFormat(distance, style, Culture.SwedishSweden, lengthFormatter) {
    Consume(buffer, writer.BytesWritten)
}
```

| Member | Contract |
| --- | --- |
| `FormatWriter(buffer: byte[])` | Borrows the array for synchronous use. Starts at offset zero. |
| `BytesWritten: int` | Read-only length of the committed UTF-8 prefix in bytes. |
| `TryWrite(text: string) -> bool` | Appends all of the original UTF-8 bytes if space permits. Empty input succeeds even at capacity. |
| `TryWriteAscii(value: byte) -> bool` | Appends one ASCII byte. Supports numeric digits without per-digit strings. A value above 127 violates the method’s input contract. |
| `Formatter<T, TOptions>.TryFormat(value, options, culture, writer) -> bool` | External implementation hook. Returns false only for insufficient space. |
| `FormatWriter.TryFormat(value, options, culture, formatter) -> bool` | Saves the cursor, invokes the formatter hook and restores the cursor on false. The caller can retry with larger storage. |

An application's Length formatter would call the writer’s TryFormat method for the numeric portion, then TryWrite for the unit suffix. The outer call owns rollback for the complete length, including failure after the numeric formatter succeeds. A failed operation may have touched scratch bytes beyond BytesWritten. The already committed prefix must remain valid. One writer has one synchronous owner.

## Integration and qualification

Keep the existing System.Formattable.ToString(format, culture) entry point for current callers. The writer API parallels .NET’s caller-provided UTF-8 destination and insufficient-space result. Passing the formatter explicitly lets an application replace the number formatter independently of the Length type. A shared cursor adds mutable state and requires an explicit rollback boundary. [IUtf8SpanFormattable.TryFormat](https://learn.microsoft.com/en-us/dotnet/api/system.iutf8spanformattable.tryformat?view=net-10.0)

System.Globalization.DecimalFormatter shares a sized decimal representation with Decimal.ToString and writes directly into the caller’s buffer. The qualification fixture compares direct writes, a formatter issuing the same writes, and the complete Length formatter including decimal formatting. Keep options typed and validated before the hot path. The current capacity-only contract needs a Boolean. A future format-string parser can expose its own recoverable errors.

The Format extension creates an owned growing writer, invokes TryFormat once with the explicit culture and decodes the committed prefix. Formatter resolution remains open.

MoneyFormatter now passes the stored currency token and display precision to the same decimal layout as Money.Format. The default uses the localized symbol. CurrencyDisplay.Code supplies the ISO code while retaining the culture’s sign, spacing, placement and direction marks. Tests cover exact and short UTF-8 destinations.

## Duration formatting

DurationFormatter and Duration.ToString use a shared UTF-8 renderer. It divides signed ticks into days and a remainder before taking their magnitudes, computes the exact output length and writes directly into one reserved window. The writer accounts for the byte length of the culture’s fractional separator. [Allocation fixture](../experiments/composable-formatters/#duration-formatting)

## UTC instants

Instant.ToString and InstantFormatter use one preflighted UTF-8 write. Seven fractional digits preserve the complete tick value. The ordinary four-digit spelling matches the UTC shape of .NET’s round-trip date/time format. Instant also carries signed Unix ticks beyond civil years 1–9999, so UTC output uses a signed six-digit year there. Those expanded timestamps require a consumer that understands expanded years. Gregorian calendar fields come from the existing Date implementation by projection into a 400-year cycle. [.NET round-trip format](https://learn.microsoft.com/en-us/dotnet/standard/base-types/standard-date-and-time-format-strings#the-round-trip-o-o-format-specifier) · [Instant formatter reference](../../api-docs/text-numbers.md#instantformatter-development-after-preview-20)

## Local civil timestamps

LocalDateTimeFormatter preserves the existing date and clock conventions. For general display, DateTimeFormat renders the calendar date with the selected rules and writes the clock fields directly into the same destination as the date. O/o and s use the invariant numeric timestamp writer shared with Instant. O/o retains all seven fractional digits; s has whole-second precision. [Local formatter reference](../../api-docs/text-numbers.md#localdatetimeformatter-development-after-preview-20)

## Zoned timestamps

ZonedDateTimeFormatter writes the local date, time and offset already held by a resolved ZonedDateTime. It shares the invariant timestamp layout with InstantFormatter and the offset suffix with TimeOffsetFormatter. Sizing the complete timestamp before writing lets a caller retry a short destination. Like .NET’s round-trip DateTimeOffset spelling, the text carries an offset; neoCLR additionally preserves historical offset seconds. To recover the named zone, the caller supplies it to the parser. [Zoned formatter reference](../../api-docs/text-numbers.md#zoneddatetimeformatter-development-after-preview-20)

## Fixed UTC offsets

TimeOffsetFormatter pairs the existing whole-second parser with a canonical writer. The .NET custom date/time specifier `zzz` displays an offset in hours and minutes. neoCLR also has to represent values such as minus one second, so it includes seconds when needed. It writes zero as `Z`, which the existing parser accepts. This gives every supported offset a round trip, although consumers limited to minute precision require their own policy. [.NET offset format specifiers](https://learn.microsoft.com/en-us/dotnet/standard/base-types/custom-date-and-time-format-strings#the-zzz-custom-format-specifier)

## Qualifying additional locales

Keep currency identity on Money. Treat a pinned CLDR release as the source for locale defaults and keep explicit display choices, such as ISO code and fractional precision, at the call site. Before adding a profile, verify exact UTF-8 output and an undersized destination on both engines. Three examples from CLDR 48 expose different limits of the initial five-profile renderer. [Unicode number formatting](https://unicode.org/reports/tr35/tr35-numbers.html)

| Locale | Convention | Implementation status or requirement |
| --- | --- | --- |
| Hindi (India) | 12345678 groups as `1,23,45,678`. | Implemented for hi-IN. Sizing, emission and grouped parsing use primary and secondary group sizes. [Hindi data](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/hi/numbers.json) · [.NET CurrencyGroupSizes](https://learn.microsoft.com/en-us/dotnet/api/system.globalization.numberformatinfo.currencygroupsizes) |
| Arabic (Egypt) | The default numbering system uses Arabic-Indic digits, Arabic separators and directional marks. | Implemented for ar-EG. The decimal writer sizes and emits localized UTF-8 directly. Grouped floating output emits Arabic-Indic digits and separators into native storage before creating the result string. Integer and ungrouped floating output still localize the primitive renderer’s string. [Egyptian Arabic data](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/ar-EG/numbers.json) |
| French (France) | Ordinary and monetary decimals use a comma and grouping uses a narrow no-break space. The default currency is EUR. | Implemented for fr-FR. [French number conventions](https://github.com/unicode-org/cldr/blob/main/common/main/fr.xml) |
| French (Switzerland) | The ordinary decimal separator is a comma, the currency decimal separator a period, and the grouping separator a narrow no-break space. | Implemented for fr-CH. Decimal layout and parsing select the monetary separator for currency. Tests distinguish U+202F inside the amount from U+00A0 before the currency. [Swiss French data](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/fr-CH/numbers.json) |

The hi-IN profile follows CLDR 48 Hindi numeric data with the default Latin numbering system and INR as the local currency. The Single and Double N paths group the rounded integral digits in bounded native storage. The renderer uses the primary group of three, the caller’s repeating group size and the profile’s punctuation. The only managed string created is the returned text. Integer and decimal renderers place groups directly in their output buffers. [Hindi currency symbols](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/hi/currencies.json)

For Egyptian Arabic, the CLDR currency pattern begins with U+200F. A negative value adds the localized sign (U+061C followed by minus) before that pattern. The EGP symbol itself ends in U+200F. These distinctions matter when substituting an ISO code or formatting a foreign currency. The sample and tests exercise both substitutions. [CLDR 48 Egyptian Arabic number data](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/ar-EG/numbers.json) · [Currency symbols](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/ar-EG/currencies.json)

.NET documents that NumberFormatInfo.NativeDigits has no effect on numeric formatting or parsing. neoCLR deliberately renders and reads the locale’s digit set for ar-EG. This gives applications localized text directly, and requires multibyte destination sizing and culture-aware input. Keep invariant formatting for machine-readable numeric fields. [.NET NativeDigits remarks](https://learn.microsoft.com/en-us/dotnet/api/system.globalization.numberformatinfo.nativedigits?view=net-10.0#remarks)

## Default person-name template

Applications can accept PersonName at a boundary shared across naming conventions. Its default display joins the supplied given, middle and family parts and uses a complete preferred display spelling when available. JapaneseName.ToPersonName maps the known fields explicitly. That projection retains native-script components but leaves their convention-specific layout with the source object. Deriving fields from arbitrary strings and converting back into a native convention require additional information. [Sample](../../samples/formatting/)

## Japanese name formatting

JapaneseName is the first convention-specific value object. The immutable record retains family and given names and a nullable complete international spelling. JapaneseNameFormatter writes the native form in family-first order with no inserted separator. International display uses the supplied spelling verbatim and falls back to native display when absent. Rendering the value for another audience preserves the caller’s spelling and ordering choices. The two display modes do not require a Japanese numeric or date profile. [Sample and output](../../samples/formatting/)

## Person names (proposal)

Provide a default international display that can carry a complete name, including a mononym. Preserve the supplied native spelling, name locale, and any known parts or preferred order. Allow a culture-specific formatter to use those parts for local order, spacing and punctuation. A caller requesting an international form should also be able to supply a preferred alternate spelling or script.

For example, a record might supply `山田花子` as its native display and `Hanako Yamada` as the person's preferred international display. When given only the native display, the default can carry it intact. When given both name parts and romanized spellings, a formatter can compose a display for the intended audience. Changing field order and converting between scripts are separate operations. Any future transliteration service should identify generated spellings and retain the original. Qualify the model with mononyms, multiword surnames and two surnames. The interchange model, default ordering and fallback for a consumer that requires a particular script remain open design questions. [Unicode person name formatting](https://unicode.org/reports/tr35/tr35-personNames.html)

## Neo.Web request localization

An application can register request localization to select formatting conventions and a message language independently. The [loopback sample](../../samples/web/localization/Main.rvn) serves one instant and duration through English and French messages. Resources select standard formats or humanized wording. The English message can also use Swedish duration punctuation. The selected values live on the request's HttpContext and can be passed explicitly to application services. [API and matching policy](../../api-docs/neo-web.md#request-localization-development-after-preview-20)

### Where selection fits

ASP.NET Core provides ordered query, cookie and header providers, supported cultures and application defaults. Neo.Web currently selects from the header and configured defaults. It preserves the application's explicit-culture formatter contract and adds cache variance when the localization stage runs. Each endpoint can describe its intended audience with Content-Language. [ASP.NET Core request localization](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/localization/select-language-culture?view=aspnetcore-10.0), [HTTP language metadata](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.5) and [cache variance](https://www.rfc-editor.org/rfc/rfc9110.html#section-12.5.5)

Ordered query and cookie overrides and request-aware catalogue injection remain future work. JsonLocalizerFactory captures one culture and has an invocation-owned cache. A request-aware factory would need the selection from the request scope. Per-key fallback means a UI language alone cannot identify the catalogue that supplied a message. [Existing factory](../../extensions/Neo.Localization/src/Neo.Localization/Neo/Localization/JsonLocalizerFactory.rvn)

Primitive integer and floating-point formatters accept the same format string and culture as the corresponding primitive. Integer formatting sizes the UTF-8 output before reserving it. Floating-point formatting shares the bounded native rounding kernel with the string APIs. The destination adapter renders into stack storage, validates the byte-array window, then copies the complete result and marks the written bytes initialized. An undersized caller-owned buffer is unchanged. The growable string convenience can retry with the required capacity. The private destination binding requires matching interpreter, code generator and native host revisions. [Measurements](../experiments/composable-formatters/#numeric-writer-measurements)

## String interpolation and composite formatting

Raven preserves interpolation as an ordered sequence of literal segments and
expression holes. Each hole retains its expression and optional format and
alignment. Alignment can be a constant Int32 expression on either target.
On neoCLR, executable string interpolation writes those parts to one
growable UTF-8 destination. A plain hole uses ordinary display. A formatted hole
shares the composite renderer and counts graphemes for alignment. The renderer
finishes each hole before evaluating the next expression.

An application can append a capture directly to its existing UTF-8 destination
with `capture.TryRender(provider, writer)`. Both rendering operations are extensions in `System.Text`. A `DateTimeFormat` supplies its selected calendar directly to formatted date fields.
The writer extension owns one rollback
boundary across literals, formatted fields and grapheme alignment.

A captured interpolation retains the values evaluated at its creation.
The tagged-template target below provides a reusable shape with positional slots. A consumer
can require particular types when it interprets those slots.

The shared syntax follows the expression, optional width and optional format of
[C# interpolation](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/tokens/interpolated).
.NET uses its own format providers and width units. The neoCLR renderer uses its
supported cultures and grapheme counts. Format availability follows the value’s
type on each target.

### Tagged-template consumers

A tag is an ordinary Raven function taking `System.Text.TaggedTemplate`.
Its return type belongs to the application. When a direct interpolation targets
that parameter, Raven emits a non-generic holder with one readonly static
`TemplateShape` for the source site. The type initializer constructs its
decoded and raw literal segments, including empty segments around adjacent and boundary
holes. Every visit to the expression evaluates the holes once, left to right,
and binds a new shallow snapshot of their values. Equal text at different
sites has distinct identity. Static storage follows neoCLR's execution lifetime.

`TaggedTemplate` supplies positional values in their original types. For a
consumer that needs field names, alignment or format metadata, Raven also
supports `FormattableText`. A tag can read the original escape spelling and multiline indentation
through `RawSegments`. Both lists use the same hole boundaries and belong to
the shared shape. Raven supplies them through an ordinary target-typed argument. [Executable example](../../samples/interpolation-capture/TaggedTemplate.rvn).
[JavaScript tagged templates](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Template_literals#tagged_templates)

### Rendering one capture on .NET and neoCLR

| Operation | .NET | neoCLR |
| --- | --- | --- |
| Capture type | `System.FormattableString` | `System.Text.FormattableText` |
| Inspect captured data | `Format` and `GetArguments()` | `Parts` and the `InterpolationPart.Field` pattern |
| Render with invariant culture | `message.ToString(CultureInfo.InvariantCulture)` | `message.Render(Culture.Invariant)` |
| Render in Swedish | `message.ToString(CultureInfo.GetCultureInfo("sv-SE"))` | `message.Render(Culture.SwedishSweden)` |

Both samples capture `"Readings ${meter.Next():N2} / ${meter.Next():N2} $unit"`.
The two calls to `Next()` run left to right at capture time and return 1 and 2.
Before rendering, both samples sum the captured integers to get 3. On .NET,
`$unit` occupies position `{2}` in the composite format. On neoCLR, the field
retains the identifier `unit` alongside its value `kPa`.
Each render applies `N2` to those same values using the supplied culture.

The invariant render produces `Readings 1.00 / 2.00 kPa` and the Swedish render produces
`Readings 1,00 / 2,00 kPa`. The read count stays at two after both renders.

[.NET sample](https://github.com/marinasundstrom/raven/blob/main/samples/strings/string-interpolation-capture.rav) · [neoCLR sample and expected output](../../samples/interpolation-capture/README.md)

### Target-typed interpolation for structured logging (development)

When the expected type is `System.Text.FormattableText`, Raven on neoCLR
captures literals and holes in source order. Each hole evaluates once.
`Parts` exposes a frozen sequence. A field retains its original value, its
format and its signed alignment. Simple identifiers also supply a field
name. Expressions without a simple identifier have an empty name and can be
identified by position. Ordinary string interpolation keeps eager display.

```raven
logger.LogStructured(LogLevel.Information, EventId(42, "RequestCompleted"),
    "Status [${status,4:D2}]")
```

A sink can read the integer and its metadata directly or call the supplied
invariant text formatter. A caller can also render the same capture under an
explicit culture, or concatenate captures before rendering. Capturing boxes
value types and retains references, so later renders can observe mutations.
A direct `LogStructured` call asks the receiver whether the level is enabled before
it constructs the capture. Disabled calls skip every hole. A capture constructed
earlier retains the values evaluated at its own creation.

If equally good overloads accept `string` and `FormattableText`, a direct
interpolation with holes selects capture. A plain literal or string variable
selects string. Other arguments still determine which overloads are applicable.
Adding a capture overload can change the selected method when callers recompile.
C# gives custom interpolated-string handlers a comparable preference. Its
handler constructor can use an output Boolean to skip the append operations.
[Microsoft’s handler example](https://learn.microsoft.com/en-us/dotnet/csharp/advanced-topics/performance/interpolated-string-handler)
and [Raven checks](../../samples/structured-logging/OverloadChecks.rvn).
