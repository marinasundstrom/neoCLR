# Casing and decimal reporting

<a id="casing-and-decimal-reporting-development"></a>

The native **text model is Unicode text**; **UTF-8 is the native storage representation**.
String exposes grapheme and scalar views. Character represents one grapheme cluster, potentially
containing several scalar values. Scalar APIs currently use uint and UnicodeScalar helpers;
a dedicated rune type is not implemented. Byte represents one encoded byte.

Use matching runtime, System library and compiler references.

[String](xref:System.String) provides `ToUpperInvariant()` and `ToLowerInvariant()`.
Both return String using **Unicode 17 full default casing**. They can expand text
and change byte, scalar and grapheme counts. Uppercasing `Straße ﬃ` yields `STRASSE FFI`;
lowercasing `ΟΣ` yields `ος`, and `İ` yields `i` plus a combining dot. Context uses
the original text. There is no normalization, locale selection or titlecasing.

The familiar .NET names do not promise identical results: full expansions and final
sigma differ from the tested .NET 10 invariant methods. Casing is also separate from
[StringComparer.OrdinalIgnoreCase](xref:System.StringComparer), which retains its
simple-fold equality/hash policy. Existing String references remain unchanged.
Grapheme segmentation still uses its documented Unicode 16 data.

[Int64](xref:System.Int64) provides:

| Member | Contract |
| --- | --- |
| `Parse(value: string)` | `Result<long, NumberParseError>`; optional ASCII sign and one or more ASCII digits. Leading zeros and negative zero are allowed. |
| `ToString()` | ASCII decimal, negative sign only when needed, no grouping or leading zeros; round-trips every Int64 value. |
| `MinValue` | Static read-only property: -9223372036854775808. |
| `MaxValue` | Static read-only property: 9223372036854775807. |

The bounds are properties, not compile-time constant fields. No format strings,
styles or culture providers are supported. Unlike default .NET parsing, whitespace
is rejected. Separators, prefixes, NUL and non-ASCII digits are also invalid.

[NumberParseError](xref:System.NumberParseError) is a standard Raven union:
`InvalidFormat` means the whole input does not match the grammar; `Overflow` means
valid decimal text lies outside the range. Format validation comes first, so an
oversized number followed by `x` is InvalidFormat. Match cases through Raven patterns.
An uninitialized error union has no active value; Parse returns active errors only.

The executable report consumer is maintained in
`docs/experiments/casing-integer/Main.rvn` in the repository.


<a id="number-and-concrete-parse-development"></a>

## Number and concrete Parse

[Number](xref:System.Number) supplies static `Zero`, `One`, the binary
`+`, `-`, `*`, `/` operators, and inherited `CompareTo`. Implementers are SByte,
Byte, Int16, UInt16, Int32, UInt32, Int64, UInt64, Single and Double, plus the
development native Decimal value type described below. Boolean and
Character are not numbers. The eleven Number implementations above also implement
`System.Parsable` with `type ParseError = NumberParseError` in development builds after Preview 20.
IntPtr (`nint`) and UIntPtr (`nuint`) implement the same parsing contract.
They use the signed and unsigned native-width ranges, respectively.

### Parsable

The two static members return the implementing type through native `Self`:

```raven
static func Parse(text: string) -> Result<Self, Self::ParseError>
static func Parse(text: string, culture: Globalization.Culture) -> Result<Self, Self::ParseError>
```

The first overload uses the type's default grammar. For these numbers that
grammar is invariant. The second overload uses the supplied culture's numeric
conventions. Invalid input and overflow retain their distinct NumberParseError
cases. Each implementation binds the associated type `ParseError`. A generic reader with `where T: System.Parsable` can return `Result<T, T::ParseError>` from either overload.
`System.Time.Date`, `TimeOfDay` and `LocalDateTime` bind `ParseError` to `DateTimeParseError`. Their single-argument overload uses `Culture.Current`. Their two-argument overload uses the supplied culture. Malformed text yields `InvalidFormat`, and invalid civil fields yield `OutOfRange`.
See the [configuration reader sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/parsable/Main.rvn).

### Numeric operations

Integer addition/subtraction/multiplication wrap at the destination width. Integer
division truncates toward zero; zero division and signed Int32/Int64 minimum divided
by -1 raise terminal Fault. Narrow signed division follows promoted integer
arithmetic and wraps when narrowed. Floating operations retain IEEE behavior;
CompareTo orders NaN below finite numbers and compares NaNs equal, while operators
retain their IEEE rules. Zero/One are properties, not compile-time constants.

The legacy CLI importer supports closed static application functions constrained solely
by `Number`, specialized for these ten concrete types. It does not yet admit
arbitrary user-defined numeric types, generic classes, additional constraints or
open runtime generic dispatch. General static/default/access-controlled interface
support is further platform work, not a restriction inherent in the API design.

Every listed numeric type has concrete Parse; Boolean has Parse only. All numeric parsers use
[NumberParseError](xref:System.NumberParseError), with InvalidFormat/Overflow.
[BooleanParseError](xref:System.BooleanParseError) has InvalidFormat only.

Integers accept an optional ASCII sign and one or more ASCII digits, including
leading zeros. Unsigned `-0` succeeds; negative nonzero values overflow. Floating
parsers accept an optional sign, decimal mantissa (`1`, `1.`, `.5`, `1.5`) and optional
`e`/`E` exponent with optional sign and required digits. Exact `NaN`, `Infinity`,
`+Infinity`, `-Infinity` are accepted; numeric overflow is an error and underflow may
round to signed zero. Single rounds to its own precision. Boolean accepts ASCII
case-insensitive `true`/`false`. All parsers reject whitespace, grouping and locale
formats; numeric grammar validation precedes range errors.

These rules deliberately differ from default .NET parsing: they have typed Result
errors, strict whole-text grammar and numeric floating overflow errors. No culture,
style options, implicit byte decoding or general formatting interface is introduced.


Development Number is nongeneric. Its displayed compiler-reference signatures use
[the Self transport marker](xref:System.Runtime.CompilerServices.Self); Raven source
writes `Self` for the concrete implementing type. This marker has no constructible
runtime value. Change old `where T: Number<T>` constraints to `where T: Number` and
rebuild against matching references. The numeric importer retains native Self
dispatch while specializing its currently supported closed helper functions.


The separate native metadata/compiler integration branch now emits the unchanged
Number interface and imports it into a separately compiled ordinary struct and
consumer. Direct operators, identities and ordering execute. This is a contract
integration checkpoint, not completion of source-built numeric primitives or generic
Number emission on that newer path; the older bridge's closed specialization evidence
above remains distinct.


<a id="ordinal-replacement-development"></a>

## Ordinal replacement

[String.Replace(oldValue, newValue)](xref:System.String) returns immutable text after
replacing exact, non-overlapping matches. Empty replacement deletes; unchanged text
retains its reference. Both arguments must be non-null and the search must be
non-empty; empty search faults with RuntimeError. Matching uses UTF-8 without culture
or normalization. Unlike .NET's nullable replacement overload, use empty text for
deletion. The shared service has interpreter and experimental ARM64 coverage; full
native core bootstrap remains work in progress.


<a id="minimal-arithmetic-capabilities-development"></a>

## Minimal arithmetic capabilities

System.Numerics provides four public nominal interfaces in System.Runtime:
AdditionOperators (`+`), SubtractionOperators (`-`), MultiplyOperators (`*`) and
DivisionOperators (`/`). Each has one static operator with signature
`(left: Self, right: Self) -> Self`. Self means the implementing type; both operands
and the result have that type. Implementations must explicitly declare conformance
and supply the exact operator. Supporting an operator alone does not establish
interface membership. These contracts do not provide ordering, parsing or conversions.

Number inherits all four and retains `ComparableTo<Self>`, Zero, One and its existing
operator declarations. The eight fixed-width integer types, Single and Double gain
these capabilities through Number; their arithmetic behavior is unchanged. Integer
addition/subtraction/multiplication wrap and invalid integer division faults. Floating
operations keep their existing semantics. Custom types choose and document their
operator domain/failure policy. No interface here promises recoverable Result errors.

For example, the validated native consumer uses:

```raven
static func Add<T>(left: T, right: T) -> T where T: AdditionOperators => left + right
```

The [consumer](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/numerics-interfaces/LibraryConsumer.rvn) also forwards
Number-constrained parameters to Add and implements the capabilities on a Complex
demo without imposing ordering. Native interpreter/JIT/AOT support closed nongeneric
interface bounds and static Self dispatch, including imported top-level functions and static class methods.
Mixed operand/result types, checked default interface operators, instance Self
specialization and production Complex semantics are outside this initial surface.
Rebuild consumers against the matching library/compiler bundle. Ordinary Raven/.NET
continues using the platform's System.Numerics APIs; these interfaces are NeoCLR APIs.

## Floating special values — development

Single and Double each expose constant fields `NaN`, `PositiveInfinity`, and
`NegativeInfinity`, following .NET. They require no initialization or storage.
Use `IsNaN(value)` to recognize NaNs, not `value == NaN`: floating equality
operators still treat NaNs as unequal, while typed Equals treats NaNs as equal.
`IsInfinity`, `IsPositiveInfinity`, `IsNegativeInfinity`, and `IsFinite` classify
the same primitive value without allocation. Finite includes both signed zeros.
NaN sign/payload is not part of the public constant's contract; classification
accepts every NaN representation. Formatting and parsing keep the existing invariant
NaN/Infinity spellings. These are current development APIs, not published-release claims.

## Decimal (development)

`System.Decimal` is a Raven value type with a 96-bit unsigned coefficient, a sign,
and a stored scale from 0 to 28. It implements the existing `Number`,
`EquatableTo<Decimal>` and `Formattable` contracts. It has no NaN or infinity.
There are no additional numeric capability interfaces in this increment.

Like .NET Decimal, arithmetic uses base-ten values and rounds discarded digits to
nearest, ties to even. Equivalent scales and signed zeros compare equal and have
matching hashes. General formatting preserves the stored scale: `1.00` remains
`1.00`. This is a logical representation contract, not a CLR binary-layout guarantee.

The native reference documents constructors from integers and coefficient words,
`Zero`, `One`, `MinusOne`, `MinValue`, `MaxValue`, `Scale`, arithmetic and comparison
operators, `CompareTo`, `Equals`, `GetHashCode`, `IsZero`, `IsNegative`, `Abs`,
`Negate`, `Round`, `Floor`, `Ceiling`, `Truncate`, and `GetBits`.
`GetBits(value)` allocates four independent words in low/middle/high/flags order;
`GetBits(value, destination: Span<int>)` writes those words into caller storage.

`ToDouble() -> double` rounds the exact base-ten value to the nearest binary64
value, choosing the even neighbor on a tie. Every Decimal fits within the
binary64 exponent range. A negative decimal zero produces a negative Double
zero.

`ToSingle() -> float` rounds the decimal coefficient directly to 24 bits of
binary precision, with the same ties-to-even and signed-zero behavior.
For example, the decimal `1.0000000596046447753906250001m` lies just above
the midpoint between `1` and the next Single. ToSingle selects the next
Single. Converting to Double first loses the final increment, and the
subsequent Single conversion rounds the midpoint to `1`.

`Decimal.FromSingle(value: float) -> Result<Decimal, DecimalConversionError>`
uses the exact binary32 input. For example, a Single parsed from `"1.23"`
converts to `1.230000019073486328125m`. Binary32 widens exactly to binary64,
so FromSingle shares the decimal rounding and error handling of FromDouble.

`Decimal.FromDouble(value: double) -> Result<Decimal, DecimalConversionError>`
rounds the exact binary value once to the available coefficient and scale.
For example, converting a Double containing `1.23` produces
`1.2299999999999999822364316060m`. Binary zero and magnitudes that round
to decimal zero produce positive zero with scale 0. Match the error union to
distinguish the two failures:

| Case | Input |
| --- | --- |
| `NonFinite` | NaN, positive infinity or negative infinity |
| `Overflow` | A finite value outside Decimal's range |

`(float)decimalValue` and `(double)decimalValue` select the rounding precision
from the destination type. Casting a Single or Double to Decimal terminates
on nonfinite input or overflow. Use FromSingle or FromDouble
when the caller needs to recover from either failure.

The rounding follows [.NET 11's conversion rules](https://learn.microsoft.com/en-us/dotnet/core/compatibility/core-libraries/11/decimal-biginteger-floating-point-conversions).
These methods operate on numeric values independently of culture.

`Parse(text)` returns `Result<Decimal, NumberParseError>` and accepts an optional
ASCII sign and decimal point. It rejects whitespace, exponents and grouping.
The explicit-culture overload uses the existing strict numeric grouping policy.
`TryParse` accepts nullable input and resets its out value to zero on failure.
Excess fractional precision is rounded; an unrepresentable magnitude is `Overflow`.

`ToString()` is invariant. Format overloads use current or explicit culture and
support G/G0 and F/N/C with precision 0–99. C is a lower-level convenience that uses the culture’s default currency. Custom patterns, exponential formatting,
and integral extraction conversions are outside this foundation.
Invalid format/scale, arithmetic overflow and division by zero use neoCLR's current
terminal `System.Panic` contract, rather than recoverable CLR arithmetic exceptions.

Arithmetic scratch storage is an ordinary value type; it does not create byte or
limb arrays. Formatting allocates output storage and a String. Interface/Object
conversion may box; explicit-culture parsing may allocate normalized text. No
claim of zero allocation for the complete API is made.

The caller-storage `Span<int>` overload currently requires interpreter execution:
native/JIT slice lowering supports byte views only. The allocating `GetBits(value)`
overload is available across the execution modes. This is a backend gap, not a
permanent Decimal restriction.


## Monetary values (development)

Prefer `System.Globalization.Money`, a record struct with readonly
`Amount: Decimal` and `Currency: Currency` components. Construction preserves all
Decimal precision. Equality and hashing include currency identity and numerical
Decimal equality; positional deconstruction is supported. Named `let Money(amount, currency) = value` and unnamed `let (amount, currency) = value` declarations bind components directly. Refutable patterns, such as `Money(amount, Currency.SEK)` or matching an object input, require an exiting `else` branch. The default is zero
with `Currency.Unspecified` (XXX). No implicit conversion discards currency.

`Money.Parse(text, currency, culture)` and
`currency.ParseAmount(text, culture)` return
`Result<Money, NumberParseError>`. An explicit expected currency is required:
ambiguous symbols never select a denomination. Parsing accepts the expected symbol
or uppercase ISO code, exact locale spacing and direction marks, and valid groups
of three. Bare numbers, mismatched symbols and malformed grouping are rejected.
Overflow is reported separately; fractional input retains Decimal precision rather
than rounding to the currency's display digits.

`Format(culture)` uses stored currency identity and default display precision;
`Format(precision, culture)` selects 0–99 digits. `Formattable.ToString(format,
culture)` accepts empty or C/c with optional precision. Unsupported formats fault.
Parameterless `ToString()` retains the generated record diagnostic representation.
Display rounding is ties-to-even and never changes the record. Culture affects
presentation, never currency conversion. No cross-currency arithmetic, exchange
rates or cash rounding are supplied.

`Currency` is an immutable identity with `Code`, `DecimalDigits`, `GetSymbol(culture)`,
typed/boxed equality, hash and code `ToString`. The bounded catalog is SEK, ILS,
GBP, USD, EUR, JPY, INR, EGP, CHF and Unspecified/XXX. `Currency.Parse(code)` requires exact uppercase
codes and returns `Result<Currency, CurrencyError>` (`UnsupportedCode` otherwise).
JPY defaults to zero fractional display digits, others to two. Lower-level
`Currency.Format(decimal, culture)` and its explicit precision overload remain
available, as does Decimal C formatting.

`NumberFormat` exposes Currency, CurrencySymbol, CurrencyDecimalDigits,
CurrencyDecimalSeparator, CurrencyGroupSeparator, CurrencyGroupSizes,
CurrencyPositivePattern, CurrencyNegativePattern, CurrencyNegativeSign and
CurrencyDirectionMark. Group sizes are fresh snapshots. Pattern indexes follow
.NET numbering (positive 0/3, negative 1/8). Swedish uses NBSP and U+2212;
Hebrew currency output includes U+200F and negative U+200E. Ordinary numeric signs
remain ASCII. These bounded CLDR-derived policies are not full NumberFormatInfo,
NumberStyles.Currency, accounting formats or customizable culture providers.

`Language.IsRightToLeft` is true for Hebrew and false for English, Swedish and
Undetermined. This is default writing direction, not a Unicode bidi layout engine.

For numeric display, derive an immutable [NumberFormat](/docs/api/System/Globalization/NumberFormat/) with `WithGroupSeparator(separator)`. The N format uses the supplied string between groups. An empty string suppresses the marks. Decimal punctuation, group sizes and currency conventions come from the original descriptor. Parsing continues to use the culture supplied to the parser.

## Composable UTF-8 formatting (development)

Import `System.*` and call `formatter.Format(value, options, culture)` to return a string. This extension invokes the formatter once, grows its owned UTF-8 destination as needed, and decodes the committed bytes. Empty output returns an empty string. Allocation limits and a formatter returning false on this growing writer cause terminal failure.

Construct a System.FormatWriter over a caller-owned byte array and read BytesWritten to locate the committed prefix. A writer has one synchronous owner. TryWrite appends an entire string, including an empty string at capacity. TryWriteAscii writes one byte in the range 0–127. An out-of-range byte faults, including when the buffer is full. Both operations return false for insufficient capacity.

Implement System.Formatter<T, TOptions> to supply a representation for an application or framework type. Pass the formatter and a format provider to the writer’s TryFormat method. Each invocation saves the current cursor. A formatter that cannot fit its output returns false, and the writer restores that cursor. Earlier committed bytes remain available. Treat bytes beyond BytesWritten as scratch. Retry with a larger destination or use a shorter representation. Calling the implementation hook directly bypasses the writer’s rollback boundary.

System.Globalization.DecimalFormatter accepts Decimal and a Decimal format string. It shares specifier validation, ties-to-even rounding, grouping and currency placement with Decimal.ToString. It checks the complete UTF-8 byte length and writes directly into the caller’s storage. A short destination returns false before any decimal bytes are written.

System.Globalization.MoneyFormatter implements Formatter<Money, string>. Construct MoneyFormatter() for the localized currency symbol or MoneyFormatter(CurrencyDisplay.Code) for the stored three-letter code. Both TryFormat and the Format convenience method accept an empty string or C/c for the currency’s default precision, or C/c followed by one or two digits for 0–99 decimal places. Invalid formats fault. Culture determines separators, sign, token placement and spacing. For example, USD appears as `USD 1,234.50` in en-US and `1 234,50 USD` in sv-SE. Display rounding preserves the stored amount and currency. A short destination returns false and retains the committed prefix.

The [shipping-label sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/shipping-labels) uses [Neo.Units.Mass](/docs/api/Neo/Units/Mass/) to format a parcel weight in kilograms or pounds. Use `{0:g}` for grams and `{0:G}` for the default kilogram display.

The [Length sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting) composes a numeric formatter with metre, kilometre and international-mile units from [Neo.Units](/docs/api/Neo/Units/). Use `LengthFormat.WithGrouping()` for grouped display. Its nested decimal formatter receives the same formatting conventions and writer as its caller.

Single and Double N/n formatting rounds to the requested fixed precision before grouping. Built-in separators use the native UTF-8 path. With a custom separator, the floating formatter substitutes the separator in the native grouped text before committing the result.

### Hindi (India) numeric profile

`Culture.HindiIndia` selects `hi-IN` and `Language.Hindi`. Both `NumberGroupSizes` and `CurrencyGroupSizes` return a fresh array containing 3 and 2, in order from the units digit. Other built-in profiles return a single repeating size of 3. Numeric N formatting and decimal C formatting apply grouping after rounding. F formatting remains ungrouped. Culture-aware parsing accepts ungrouped input or correctly placed separators. Money retains its stored currency. INR uses the rupee sign in hi-IN and defaults to two decimal places. The profile uses Latin digits and invariant date/time rules.

### Arabic (Egypt) numeric profile

`Culture.ArabicEgypt` uses `Language.Arabic`, the digits ٠١٢٣٤٥٦٧٨٩, decimal separator ٫ (U+066B), and thousands separator ٬ (U+066C). Numeric signs start with U+061C ARABIC LETTER MARK. Group sizes are [3]. Floating scientific notation uses أس for the exponent. The local infinity and NaN tokens are ∞ and ليس رقمًا. The culture-aware parsers validate the localized tokens and the positions of group separators. Parameterless numeric conversion and one-argument parsing retain their existing invariant contracts.

`Currency.EGP` has two default fractional digits. Egyptian currency output puts the sign first when present, then U+200F RIGHT-TO-LEFT MARK, the amount, a nonbreaking space and the token. The EGP symbol ج.م. includes a final U+200F. ISO codes and US$ carry no trailing mark. Formatted text retains these characters even when a terminal displays them invisibly. This profile covers numeric and monetary presentation.

### French (Switzerland) numeric profile

`Culture.FrenchSwitzerland` selects `fr-CH` and `Language.French`. NumberFormat exposes a comma for NumberDecimalSeparator and a period for CurrencyDecimalSeparator. NumberGroupSeparator and CurrencyGroupSeparator both use U+202F NARROW NO-BREAK SPACE in groups of three. For 1234.5, N2 produces `1 234,50` and C produces `1 234.50 CHF`. The suffix begins with U+00A0 NO-BREAK SPACE. Numeric and monetary parsing check the separators for their respective formats. The default currency is `Currency.CHF` with two fractional digits. Money preserves its stored currency and supports localized symbols such as `$US` or explicit ISO codes.

### Duration formatting

`System.Globalization.DurationFormatter` implements `Formatter<System.Time.Duration, string>` and shares its UTF-8 rendering path with Duration.ToString. Empty, c, t and T use the invariant constant form. Lowercase g omits zero days, omits a zero fraction and trims trailing fractional zeros. Uppercase G always includes days and seven fractional digits. Both g and G use the supplied culture's fractional separator. All representations use ASCII digits and preserve the full signed tick range. An unsupported specifier faults.

Use `formatter.Format(value, "g", culture)` for a string or `writer.TryFormat(value, "g", culture, formatter)` to append to existing storage. Insufficient capacity returns false and leaves the committed prefix intact. [Sample and output](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

### Common person names

Use `System.Globalization.PersonName` as the default application name value. Supply the given name first, then the optional family name. Use the named `MiddleName` and `PreferredDisplayName` arguments for additional parts or a complete display spelling. A mononym fits in GivenName. Fields preserve supplied text, including multiword names.

`PersonNameFormatter.Format(name, culture)` returns the preferred display name verbatim when supplied. Otherwise it joins nonempty given, middle and family parts in that order with one space between parts. This common display order is independent of the display culture. For a bounded UTF-8 destination use `writer.TryFormat(name, (), culture, formatter)`. Insufficient space returns false and restores the previous committed prefix.

`JapaneseName.ToPersonName()` copies the given and family fields, leaves MiddleName absent, and carries PreferredInternationalSpelling into PreferredDisplayName. Without a preferred spelling, the common formatter uses its own display order. Retain the JapaneseName for native rendering. [Sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

### Japanese names

`System.Globalization.JapaneseName(FamilyName: string, GivenName: string, PreferredInternationalSpelling: string? = null)` is an immutable record. The first two properties hold the parts exactly as supplied. The third is an optional complete display spelling, including any chosen order, spaces or diacritics.

`JapaneseNameFormatter` implements `Formatter<JapaneseName, NameDisplay>`. Use `NameDisplay.Native` to write the family name followed immediately by the given name. Use `NameDisplay.International` to write the preferred spelling verbatim. Omitting it or supplying null selects the native fallback. The choice is explicit for every display culture. For a string, call `formatter.Format(name, display, culture)`. With a bounded destination, `writer.TryFormat(name, display, culture, formatter)` returns false and restores the committed prefix if the full name cannot fit. [Executable example](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

## TimeOffsetFormatter (development after Preview 20)

`System.Globalization.TimeOffsetFormatter` implements `Formatter<System.Time.TimeOffset, unit>`. Its `Format(value: TimeOffset, culture: Culture) -> string` convenience method and `TimeOffset.ToString() -> string` use the same ASCII representation. Zero becomes `Z`. Other offsets include a sign, two hour digits and two minute digits separated by a colon. A nonzero seconds field adds another colon and two digits. All outputs round-trip through `TimeOffset.Parse`, including both 18-hour limits.

`TryFormat(value: TimeOffset, options: unit, provider: FormatProvider, writer: FormatWriter) -> bool` appends one, six or nine bytes. It returns false when the complete representation cannot fit and preserves the committed prefix. The invariant offset spelling needs no formatting descriptor.

## InstantFormatter (development after Preview 20)

`System.Globalization.InstantFormatter` implements `Formatter<System.Time.Instant, unit>`. Both `Format(value: Instant, culture: Culture) -> string` and `Instant.ToString() -> string` return Gregorian UTC in ASCII, with seven fractional digits followed by Z. Culture is explicit for composition. The year uses four digits for 0001 through 9999. Other years use a sign and six digits, including `+000000` for the year before 0001.

`TryFormat(value: Instant, options: unit, provider: FormatProvider, writer: FormatWriter) -> bool` appends the same 28 or 31 bytes. Insufficient capacity leaves the committed prefix intact. Every output round-trips through `Instant.Parse` at 100 ns precision, including both signed Unix tick limits. Expanded years require Z and a valid Gregorian date. The ordinary four-digit parser continues to accept explicit offsets and optional fractions of one through seven digits.

## ZonedDateTimeFormatter (development after Preview 20)

`System.Globalization.ZonedDateTimeFormatter` implements `Formatter<System.Time.ZonedDateTime, unit>`. Both `Format(value: ZonedDateTime, culture: Culture) -> string` and `ZonedDateTime.ToString() -> string` render the stored local Gregorian date and clock time with seven fractional digits. The suffix records the actual UTC offset as Z, signed HH:mm, or signed HH:mm:ss for historical offsets with nonzero seconds. The ASCII spelling is independent of culture.

`TryFormat(value: ZonedDateTime, options: unit, provider: FormatProvider, writer: FormatWriter) -> bool` appends the same 28, 33 or 36 bytes. If the timestamp cannot fit, it returns false and preserves the committed prefix. Supply the original named zone to `ZonedDateTime.Parse(text, zone)` to recover the same instant and zone under the same rules. The numeric offset distinguishes the two occurrences of an overlapping local time. Persist the zone identifier separately when the reader needs to recover it.

## LocalDateTimeFormatter (development after Preview 20)

`System.Globalization.LocalDateTimeFormatter` implements `Formatter<System.Time.LocalDateTime, string>`. The inherited `Format(value, options, culture) -> string` convenience and `LocalDateTime.ToString(format, culture)` share a UTF-8 writer. Parameterless `ToString()` uses the current culture. Every representation describes a civil time without a zone or offset.

| Format | Output |
| --- | --- |
| Empty or `G` | The culture’s date order, date/time separator, clock convention and seven fractional digits. US English uses a twelve-hour clock and AM/PM. Swedish uses a decimal comma. |
| `O` or `o` | Invariant Gregorian `yyyy-MM-ddTHH:mm:ss.fffffff`. Parse with `Culture.Invariant` to recover every tick. |
| `s` | Invariant Gregorian `yyyy-MM-ddTHH:mm:ss`, at whole-second precision. |

`TryFormat(value: LocalDateTime, options: string, provider: FormatProvider, writer: FormatWriter) -> bool` returns false when the complete representation cannot fit and preserves the committed prefix. UTF-8 sizing includes multibyte separators. Unsupported formats fault as in LocalDateTime.ToString. For a separately selected calendar, DateTimeFormat.FormatLocalDateTime retains its typed calendar range error.

## DateFormatter (development after Preview 20)

`System.Globalization.DateFormatter` implements `Formatter<System.Time.Date, string>`. Call `Format(date, options, culture)` for a string or `TryFormat(date, options, culture, writer)` to append UTF-8. Both share the renderer used by `Date.ToString()`, which selects the current culture. Empty, `G` and `d` use the culture’s short date convention and default Gregorian calendar. `O` and `o` always produce Gregorian `yyyy-MM-dd`. Unsupported specifiers fault.

For a custom date, use `ddd` or `dddd` for abbreviated or full weekday names and `MMM` or `MMMM` for month names. Combine them with `d`, `dd`, `M`, `MM`, `yy` or `yyyy`. A single `d` still selects the standard short date. Supported separators are space, comma, period, hyphen and `/` (the culture’s date separator). Enclose other literal text in single quotes. These are display patterns. Parsing continues to accept the existing numeric forms.

For an explicit calendar, obtain a `DateTimeFormat` with `WithCalendar(calendar)`. Its `TryWriteDate(date: Date, format: string, writer: FormatWriter) -> Result<bool, InvalidDateError>` returns `Ok(true)` on success, `Ok(false)` when the entire date cannot fit, or a typed failure for a date outside the selected calendar’s range. Both failure paths preserve the committed prefix. The invariant formats work across the full Gregorian range.

Egyptian Arabic general and short date formats use Arabic-Indic digits in
`yyyy-MM-dd` order, for example `٢٠٢٤-٠٢-٢٩`. `Date.Parse` also accepts
`2024-02-29` with that culture. Each date must use one digit set throughout.
`LocalDateTime.Parse` selects the digit set independently for the date and clock,
so both the fully localized `٢٠٢٤-٠٢-٢٩T١٣:٠٤:٠٥٫٠٠٠٠٠٠١` and the earlier
ASCII-date spelling round-trip at the same tick.

## TimeOfDayFormatter (development after Preview 20)

`System.Globalization.TimeOfDayFormatter` implements `Formatter<System.Time.TimeOfDay, string>`. Use `Format(value, options, culture)` to return a string or `TryFormat(value, options, culture, writer)` to append to a UTF-8 destination. Both share the clock renderer used by `TimeOfDay.ToString()`, which uses the current culture. A short destination returns false and preserves the committed prefix. Unsupported specifiers fault.

| Format | Output for one tick after 13:04:05 |
| --- | --- |
| Empty or `G` | All seven fractional digits in the selected culture, e.g. `1:04:05.0000001 PM` in US English or `13:04:05,0000001` in Swedish. |
| `t` or `T` | The culture’s short or long clock, e.g. `1:04 PM` or `1:04:05 PM` in US English. |
| `O` or `o` | Invariant `13:04:05.0000001`. Parse with `TimeOfDay.Parse(text, Culture.Invariant)` to recover every tick. |

`TimeOfDay.Parse` and `LocalDateTime.Parse` read one to seven fraction digits.
For Swiss French, `13:04:05,0000001` is one tick after 13:04:05. Egyptian Arabic
renders the same tick as `١٣:٠٤:٠٥٫٠٠٠٠٠٠١`. Its general, short and long clock formats use Arabic-Indic digits (U+0660–U+0669), with U+066B before a fraction. The Egyptian Arabic parser accepts either Arabic-Indic or ASCII digits throughout a clock. Mixing digit sets yields `InvalidFormat`. UTC offsets and invariant round-trip output retain ASCII digits. Both parsers also accept
the previously supported period for these cultures. In local timestamps, both
profiles accept the formatter’s `T` joiner and the previously supported space.

## DateTimeFormatter (development after Preview 20)

`System.Globalization.DateTimeFormatter` implements `Formatter<System.Time.DateTime, string>` for APIs that accept either a civil or a resolved zoned time. Use `Format(value, options, culture)` to return a string or `TryFormat(value, options, culture, writer)` to append UTF-8. Both paths preserve all seven fractional digits.

| Format | Civil value | Zoned value |
| --- | --- | --- |
| Empty or `G` | Date order, clock and fractional separator of the supplied culture | Same local display, followed by a space and the actual UTC offset |
| `O` or `o` | Invariant Gregorian civil timestamp | Invariant timestamp with its actual offset, including offset seconds where needed |

`DateTime.ToString()` uses the current culture. `ToString(format, culture)` takes an explicit culture. An inactive union formats as an empty string. A short destination returns false and retains its committed prefix. Unsupported specifiers fault. To read invariant output, use `LocalDateTime.Parse(text, Culture.Invariant)` for a civil value or `ZonedDateTime.Parse(text, originalZone)` for a zoned value. The zone identifier is supplied separately.

## GuidFormatter (development after Preview 20)

`System.Globalization.GuidFormatter` implements `Formatter<Guid, string>`. Empty and D produce the 36-byte hyphenated representation. N produces 32 lowercase hexadecimal digits. B and P enclose the hyphenated form in braces or parentheses (38 bytes). Specifiers are case-insensitive. Culture does not affect output. `TryFormat(value, options, culture, writer)` preserves the committed prefix on insufficient space. Unsupported formats fault as in Guid.ToString.

## Integer formatters (development after Preview 20)

System.Globalization supplies `SByteFormatter`, `ByteFormatter`, `Int16Formatter`, `UInt16Formatter`, `Int32Formatter`, `UInt32Formatter`, `Int64Formatter`, `UInt64Formatter`, `IntPtrFormatter` and `UIntPtrFormatter`. Each implements `Formatter<T, string>` for its corresponding integer type. `Format(value, options, culture)` returns a string. `TryFormat(value, options, culture, writer)` appends the full representation or returns false with the prefix intact. G, D, F and N keep the precision, grouping and sign conventions of the corresponding ToString overload. Unsupported formats fault.

## Floating-point formatters (development after Preview 20)

`System.Globalization.SingleFormatter` and `DoubleFormatter` implement `Formatter<float, string>` and `Formatter<double, string>`. Use `Format(value, options, culture)` for a string or `TryFormat(value, options, culture, writer)` to append directly to UTF-8 storage. G, R, F, N and E follow the corresponding primitive’s precision, case and rounding rules, including special values and localized scientific notation. Empty selects G. A short destination returns false and retains its prefix. Unsupported formats fault.

### InterpolationWriter (development)

Raven targets `System.Runtime.CompilerServices.InterpolationWriter` for eager
UTF-8 interpolation. `Begin() -> InterpolationWriter` creates an independent
growable destination. The append methods return the same writer. `AppendText(text:
string)` appends text and `AppendValue(value: object?)` uses ordinary display,
with null contributing no bytes. `AppendFormatted(value: object?, format: string,
alignment: int)` selects the current culture at the first formattable field
and reuses it thereafter. Alignment from −65,536 through 65,536 counts graphemes.
Invalid alignment and unsupported type-specific formats fault. `Finish() -> string`
returns a snapshot of the accumulated text. Interpolation can grow beyond the
65,536-byte limit of a composite template.

### Captured interpolation (development)

`System.Text.FormattableText.Parts: FrozenList<InterpolationPart>` exposes
ordered `Literal(text)` and `Field(name, value, format, alignment)` cases.
A plain field has a null format. A field with alignment alone has an empty
format. Identifier holes retain their name and other holes use an empty name.
`System.Text.FormattableTextFormattingExtensions` supplies both rendering operations.
Import `System.Text.*` to call them fluently. When migrating from the development
`InterpolatedText` API, update explicit type names and recompile consumers with
the matching Raven compiler and neoCLR core library.

`Render(provider: FormatProvider) -> string` displays the captured values.
`TryRender(provider: FormatProvider, writer: FormatWriter) -> bool` appends the same
display to a UTF-8 destination. On insufficient capacity it returns false and
restores the original `BytesWritten`. Pass a `DateTimeFormat` with an explicit calendar to render date specifiers. Plain holes keep their ordinary display. Bytes beyond that prefix are scratch.
Retrying renders the stored values again, including any custom display methods.
`Concat(other: FormattableText) -> FormattableText` copies parts into an
independent snapshot. Neither operation reevaluates source expressions.
References retain their identity and value types can box.

Raven selects capture when the interpolation is expected to produce this type.
Its construction protocol is `FormattableText.Begin() -> FormattableTextBuilder`,
followed by `AppendText(text)`, `AppendHole(name, value)` or
`AppendFormattedHole(name, value, format, alignment)`. Each returns the builder.
Alignment outside −65536 through 65536 faults. `Finish() -> FormattableText`
takes a shallow snapshot. Further builder appends leave its membership intact.

A direct interpolation containing holes prefers the capture overload when both
`string` and `FormattableText` are otherwise equally good. Plain string
literals and variables select the string overload.

`System.Runtime.CompilerServices.InterpolationGuardAttribute(methodName: string,
argumentName: string)` names a public instance Boolean predicate on the
extension receiver and a preceding by-value argument to pass to it. Its
`MethodName` and `ArgumentName` properties expose those names. The supported
call shape is a unit-returning extension with by-value parameters ending in
FormattableText. The compiler tests the predicate before capturing an inline
interpolation. Other message expressions evaluate normally before the check.

### Tagged templates (development)

`System.Text.TemplateShape.Segments: FrozenList<string>` contains decoded literal
segments. `RawSegments: FrozenList<string>` holds their exact source spelling,
including escapes and multiline indentation and line endings. Segment indexes
align in both lists. A hole between two segments contributes only to `Values`.

`TemplateShape.Create(segments: string[], rawSegments: string[]) -> TemplateShape`
snapshots the two arrays and requires equal, nonzero lengths. The one-array
`Create(segments: string[])` overload uses the supplied text for both views.
Recompile existing tagged sites with the matching compiler and core to retain
the original spelling. Raven initializes each shape once per site.

`System.Text.TaggedTemplate.Shape: TemplateShape` identifies that site.
`Values: FrozenList<object?>` holds one evaluation's positional substitutions.
`TaggedTemplate.Bind(shape: TemplateShape, values: object?[]) -> TaggedTemplate`
takes a shallow snapshot and requires one fewer value than segments. Invalid
arity faults. Format clauses do not convert the captured values. Tags can
return any application-defined result. [Interpolation sample](../samples/interpolation-capture/README.md)

## Base64

`System.Text.Base64.Encode(bytes: ReadOnlySpan<byte>) -> string` produces
standard padded Base64 with no line breaks. `Decode(text: string)` returns
`Result<byte[], InvalidBase64Error>`. Empty input round-trips. The decoder
checks the alphabet, quartet length, padding position and unused bits.
`ByteOffset` identifies an invalid byte or the end of an incomplete quartet.
The strict input contract lets callers validate a single wire representation.
For comparison, .NET's Convert.FromBase64String accepts whitespace.
[RFC 4648](https://www.rfc-editor.org/rfc/rfc4648.html) ·
[.NET Convert.FromBase64String](https://learn.microsoft.com/en-us/dotnet/api/system.convert.frombase64string)
