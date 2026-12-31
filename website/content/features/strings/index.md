# Strings, characters and encoding

A string index selects a `Character`, which is one Unicode grapheme cluster.
An index into `text.Utf8Bytes` selects one byte of the same text. In the
[grapheme sample](/samples/library-grapheme-strings.rvn), a letter with a
combining accent occupies one character position and three bytes.

> **Preview availability** — These examples use the development libraries. Run the complete grapheme tour with the interpreter.

<a id="characters"></a>

## Count and iterate characters

```raven
{{GRAPHEME_COUNTS}}
```

The sample prints **4**, **12** and **37**. Those are three counts of the same
string: grapheme clusters, Unicode scalars and UTF-8 bytes. The table shows
where each character starts and ends. Byte ranges exclude the end offset.

| Character index | Text | Unicode scalars | UTF-8 byte range |
| --- | --- | ---: | --- |
| 0 | A | 1 | `0..1` |
| 1 | é (e plus combining acute accent) | 2 | `1..4` |
| 2 | 👨‍👩‍👧‍👦 (family joined by three zero-width joiners) | 7 | `4..29` |
| 3 | 🇸🇪 (Swedish flag) | 2 | `29..37` |

Pass the string to the sample’s `ShowCharacters` function and it prints the
four entries in order, one per line:

```raven
{{GRAPHEME_ITERATION}}
```

neoCLR uses Unicode 17 grapheme boundaries. If an API supplies an offset
in UTF-16 code units, convert it to a grapheme index before indexing the string.
Use iteration for a sequential scan. Locating each grapheme independently by
index can require scanning the same prefix repeatedly.

<a id="constructing-and-indexing-text-development"></a>

## Index, slice and compare

For the sample string, `text[1]` returns the complete accented character.
`text[1..3]` returns the string `é👨‍👩‍👧‍👦`: it starts at character 1 and
stops before character 3. `text[^1]` selects the last character, 🇸🇪.

The byte view uses different coordinates. `text.Utf8Bytes.Slice(1, 3)` takes
a **byte offset and a byte count**. It returns the bytes `65 CC 81` in hex:
`65` encodes the letter e and `CC 81` encodes the combining accent. Taking
only the first byte gives valid UTF-8 for e alone. Taking the first two ends
partway through the accent and cannot be decoded as valid UTF-8.

Use string ranges for text boundaries. Use the borrowed, read-only byte view
for a protocol or file format that specifies byte offsets. Call `ToArray()`
when you need an independent mutable copy. For caller-supplied grapheme
bounds, `text.Get(index)` returns `None` for an invalid index and
`text.Slice(range)` returns a failure for an invalid range. Invalid bracket
access faults. [String indexing and slicing](xref:System.String) ·
[UTF-8 view and lifetime](/docs/memory-views.html#string.utf8bytes)

<a id="conversion"></a>
<a id="encoding-foundations-development"></a>

## Convert text and bytes

The [encoding sample](/samples/library-utf8.rvn) passes the string’s
borrowed UTF-8 bytes directly to the decoder:

```raven
{{UTF8_ROUNDTRIP}}
```

`RoundTrip("café 🌍")` prints `Round trip`. Decoding malformed or truncated
UTF-8 returns a typed error. For input arriving in chunks, an incremental
decoder can retain an incomplete sequence until the next chunk.
[Encoding and stream contracts](/docs/streams.html)

<a id="char-through-object-development"></a>
<a id="explicit-comparison-policies-development"></a>

### Represent binary data as Base64

Use [`Base64`](/docs/api/System/Text/Base64/) when a text field must carry bytes.
For example, `Base64.Encode("foo".Utf8Bytes)` returns `"Zm9v"`.
`Base64.Decode("Zm9v")` returns the three original bytes in an `Ok`.
The decoder expects the standard alphabet and padding. Invalid input returns
an error with its UTF-8 byte offset.

## Work with one character

`Character.TryFromString(text)` returns `Some` for exactly one grapheme,
including the decomposed accent or the family above. Empty text and strings
with multiple graphemes return `None`.

String and Character equality use canonical equivalence. The sample’s
decomposed `é` compares equal to precomposed `é`, even though the latter uses
two UTF-8 bytes (`C3 A9`). Equality preserves both original spellings.
Use `StringComparer.Ordinal` for keys where that byte difference matters.
[Character reference](/docs/api/System/Character/index.html) · [StringComparer](xref:System.StringComparer)

## Search text

```raven
let text = "Aé👩‍💻🇸🇪\u0000Z"
let equivalent = text.Contains("é") // true
let wholeCharacter = text.Contains("e") // false
let exact = text.Contains("e", StringComparison.Ordinal) // true
let folded = "xΣKẞy".Contains("ςkß", StringComparison.OrdinalIgnoreCase) // true
```

By default a match spans complete graphemes. Ordinal search can match the
letter e inside the accented character. `OrdinalIgnoreCase` uses Unicode
simple case folding without normalization. [String search contracts](xref:System.String)

<a id="whitespace-trimming-development"></a>

### Whitespace trimming

Trimming removes Unicode whitespace at the edges and preserves interior
spaces. Use a protocol’s own rules when parsing its fields.
[String trimming](/docs/api/System/String/method_Trim.html)

<a id="string-through-object-development"></a>
<a id="explicit-interning-development"></a>

## Build text

Use concatenation for a few pieces, `String.Join` for separated elements and
`StringBuilder` for incremental output. `ToString()` returns an independent
snapshot. `AppendLine` writes LF. Supply CRLF explicitly for protocols that
require it. [StringBuilder](xref:System.Text.StringBuilder)

<a id="composite-formatting-development"></a>

## Composite formatting

`String.Format` and the matching console overloads accept indexed placeholders.
Alignment counts graphemes, so the family in the sample occupies one position
when calculating padding. A culture-first overload supplies the selected
culture to each `Formattable` value. [Formatting with culture](/features/globalization/) ·
[Date and time formats](/features/time/)

<a id="try"></a>
<a id="direction"></a>
<a id="feedback"></a>
<a id="unicode-casing-and-decimal-reports-development"></a>

## Read further

- [String API](xref:System.String) for grapheme boundaries, comparison and text operations.
- [Encoding and streams](/docs/streams.html) for partial reads, progress and errors.
- [Object equality contracts](/docs/objects.html) for content equality and hashing.
