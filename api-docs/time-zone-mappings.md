# Ambiguous local times

When clocks move back, the same local time can occur twice. Match the
result before choosing an instant. `Unique` gives one answer. `Ambiguous`
gives both answers in chronological order. For example, a booking system
can ask which occurrence the customer intended.

## Unique.Value

<a id="unique-value"></a>

**Property value:** [ZonedDateTime](xref:System.Time.ZonedDateTime). The sole instant
with the requested local civil fields.

## Ambiguous.Earlier

<a id="ambiguous-earlier"></a>

**Property value:** [ZonedDateTime](xref:System.Time.ZonedDateTime). The chronologically
earlier instant, with its actual offset and named zone.

## Ambiguous.Later

<a id="ambiguous-later"></a>

**Property value:** [ZonedDateTime](xref:System.Time.ZonedDateTime). The chronologically
later instant, with the same local fields and its own actual offset.

Skipped has no payload. Default LocalTimeMapping is inactive. Successful MapLocal
returns an active case. See [DateTime and zones](/features/time/) for the executed example.

## Unique.Deconstruct

<a id="unique-deconstruct"></a>

`func Deconstruct(out value: ZonedDateTime) -> ()` writes the unique resolved value.
The receiver is an extracted `LocalTimeMapping.Unique` case. Prefer the ordinary
`Unique(value)` case pattern when matching a mapping.

## Ambiguous.Deconstruct

<a id="ambiguous-deconstruct"></a>

`func Deconstruct(out earlier: ZonedDateTime, out later: ZonedDateTime) -> ()` writes
both resolved values in chronological order. The receiver is an extracted
`LocalTimeMapping.Ambiguous` case. The `Ambiguous(earlier, later)` case pattern uses
the same payload order. These generated case members are omitted by RavenDoc's
inline-case rendering and are documented here explicitly.

## Named zone errors (development)

| Operation | Failure type | Meaning |
| --- | --- | --- |
| `TimeZone.Find(id)` | `UnknownTimeZoneError` | Its read-only `Id: string` preserves the exact unknown IANA name, including an empty string. |
| `TimeZone.GetSystem()` | `SystemTimeZoneUnavailableError \| UnknownTimeZoneError` | An empty discovery result returns the payload-free unavailable error. An unrecognized host name reaches the caller in `Id`. |
| `zone.GetUtcOffset(instant)`, `zone.AtInstant(instant)`, `ZonedDateTime.Create(instant, zone)`, `zone.MapLocal(local)` | `TimeZoneRangeError` | The rules cover 1900–2099 inclusive for both UTC and local time. A gap or overlap within the range is a successful local mapping. |

These contracts replace the three cases of `TimeZoneError`.
`ZonedDateTime.Parse` continues to use `DateTimeParseError`.
