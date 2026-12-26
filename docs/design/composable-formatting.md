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

## Qualifying additional locales

Keep currency identity on Money. Treat a pinned CLDR release as the source for locale defaults and keep explicit display choices, such as ISO code and fractional precision, at the call site. Before adding a profile, verify exact UTF-8 output and an undersized destination on both engines. Three examples from CLDR 48 expose different limits of the initial five-profile renderer. [Unicode number formatting](https://unicode.org/reports/tr35/tr35-numbers.html)

| Locale | Convention | Implementation status or requirement |
| --- | --- | --- |
| Hindi (India) | 12345678 groups as `1,23,45,678`. | Implemented for hi-IN. Sizing, emission and grouped parsing use primary and secondary group sizes. [Hindi data](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/hi/numbers.json) · [.NET CurrencyGroupSizes](https://learn.microsoft.com/en-us/dotnet/api/system.globalization.numberformatinfo.currencygroupsizes) |
| Arabic (Egypt) | The default numbering system uses Arabic-Indic digits, Arabic separators and directional marks. | Implemented for ar-EG. The decimal writer sizes and emits localized UTF-8 directly. Grouped floating output emits Arabic-Indic digits and separators into native storage before creating the result string. Integer and ungrouped floating output still localize the primitive renderer’s string. [Egyptian Arabic data](https://github.com/unicode-org/cldr-json/blob/48.0.0/cldr-json/cldr-numbers-full/main/ar-EG/numbers.json) |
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

## Neo.Web request localization (future scenario)

An application supports Swedish formatting and English messages. A client sends `Accept-Language: sv-SE, en;q=0.8`. A useful end-to-end test would select an English resource and pass the Swedish culture to the duration formatter, producing “Elapsed time: 0:00:01,5”. This exercises independent choices for the resource language and formatting culture within one request.

Evaluate ASP.NET Core’s configurable request-culture provider order (query, cookie, then header by default), supported cultures and application default. The Neo.Web design should specify how explicit preferences interact with weighted header values, when to emit `Content-Language`, and when a cacheable response needs `Vary: Accept-Language`. [ASP.NET Core request localization](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/localization/select-language-culture?view=aspnetcore-10.0)

### Where selection fits

Neo.Web already creates an HttpContext and service scope for each request. A localization stage could select two values before invoking downstream middleware: a Culture for formatting and a supported UI language for resource lookup. Formatters can consume the former directly. Today JsonLocalizerFactory captures a single culture and keeps an invocation-owned cache, while AddLocalization registers the supplied factory as a singleton. A request-aware factory would need to obtain the selection from the request scope and keep any shared catalogues immutable. Per-key fallback also means the selected UI language alone cannot tell an endpoint which catalogue supplied an individual message. [Existing factory](../../extensions/Neo.Localization/src/Neo.Localization/Neo/Localization/JsonLocalizerFactory.rvn)

Start qualification with two formatting cultures (`sv-SE`, `en-US`), one UI language (`en`), and an application default of `en-US` / `en`. The English fallback text and the two duration representations are exercised by the [localization fixture](../../extensions/Neo.Localization/test/Neo.Localization.Tests/NeoClr/RuntimeTests/Tests.rvn). HTTP selection in this table is proposed behavior.

| Request | Proposed result |
| --- | --- |
| `Accept-Language: en-US;q=0.4, sv-SE;q=0.9` | English message with Swedish duration `0:00:01,5`. |
| `Accept-Language: sv-SE;q=0, en-US` | English message with US duration `0:00:01.5`. |
| Header absent or only an unsupported language | Use the configured defaults and return the representation. |
| Swedish and US requests overlap | Each handler retains its selected culture across an await. |

For a header-dependent cacheable representation, merge `Accept-Language` into `Vary`, including on the default response when the header is absent. Preserve existing variance such as `Accept`. An endpoint can specify `Content-Language: en` when its response is intended for English readers. A formatting region alone gives insufficient information to infer the intended audience. Endpoints serving language-independent data can leave language selection out entirely. [HTTP language metadata](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.5) and [cache variance](https://www.rfc-editor.org/rfc/rfc9110.html#section-12.5.5)

A first HTTP implementation could use the header and configured defaults. Query and cookie overrides can follow as ordered providers. Specify parent-tag lookup, wildcard handling, ties, and parsing limits before exposing the selection API. Keep application-supported format cultures and resource languages explicit, so a client-supplied tag can only select configured entries. [Language tag lookup](https://www.rfc-editor.org/rfc/rfc4647.html#section-3.4)
