# Dates, times and time zones

> **Preview availability** — The formatting sample uses the development SDK.

A meeting scheduled for 02:30 in Stockholm has a date, a local clock reading and a named zone. To send a reminder, the application also needs an instant. Import `System.Time.*` to work with those values.

## Choose a specific type

| What you know | Type | Example |
| --- | --- | --- |
| A calendar date or clock reading | `Date`, `TimeOfDay` | October 27, or 02:30 |
| Both fields together | `LocalDateTime` | October 27, 2024 at 02:30 |
| A point on the timeline | `Instant` | When the reminder fires |
| An instant and its named zone | `ZonedDateTime` | The reminder displayed in Stockholm |
| A displacement from UTC | `TimeOffset` | +02:00 |
| An elapsed interval | `Duration` | Time remaining until the meeting |

## Mapping a local time

On October 27, 2024, the clocks in Stockholm went back. The first 02:30 had offset +02:00 and the second had offset +01:00. Both are valid answers to the question “When is the meeting?” `TimeZone.MapLocal` gives the application both candidates in chronological order. At a spring-forward gap it returns `Skipped`; an ordinary clock reading yields `Unique`.

```raven
{{TIME_ZONE_SAMPLE}}
```

In the other direction, `zone.AtInstant(instant)` gives one local reading and its offset. Compare the `Instant` properties to tell whether meetings in different zones start at the same moment. Equality on `ZonedDateTime` also includes the zone’s identity. [Download the example](../../samples/library-time-zones.rvn)

<a id="duration-value-equality-development"></a>

## Arithmetic and display

Adding a `Duration` to an `Instant` advances the elapsed tick count. Adding 24 elapsed hours across a daylight-saving transition can change the local hour. To schedule the same local hour on the following day, do the arithmetic on `LocalDateTime` and map the result in the meeting’s zone.

`TimeOfDay.Add` wraps at midnight. `LocalDateTime.Add` carries into the next date and reports a failure outside years 1–9999. Two durations are equal when their signed tick counts are equal.

## When an API accepts either local or zoned values

`DateTime` is a union of `LocalDateTime` and `ZonedDateTime`. A handler that accepts either can match the incoming type directly:

```raven
{{DATETIME_UNION_SAMPLE}}
```

## Data and limits

Named-zone conversions use bundled IANA 2025b rules for UTC and local years 1900–2099. `TimeZone.Find` accepts case-sensitive IANA names and aliases. An unknown name is available as `UnknownTimeZoneError.Id`. A conversion outside the supported years returns `TimeZoneRangeError`; a gap or overlap within those years is a successful mapping. [Zone lookup and mapping errors](/docs/time-zone-mappings.html#named-zone-errors-development)

Fixed offsets support civil years 1–9999 and offsets up to ±18 hours, including historical offsets expressed in seconds. Precision is 100 ns. Leap seconds are unsupported. For deployments that rely on the host’s zone, check the [backend and system-discovery coverage](https://github.com/marinasundstrom/neoCLR/blob/main/docs/time-zones.md).

<a id="standard-formatting-development"></a>
<a id="duration-formatting-into-utf-8-development"></a>
<a id="formatting-a-fixed-utc-offset"></a>
<a id="formatting-a-utc-instant"></a>
<a id="formatting-a-zoned-date-and-time"></a>

## Format and round-trip a timestamp

The sample formatters can return a string or write into a caller’s UTF-8 destination. Choose the representation according to what the reader or parser needs. [Runnable formatting sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/formatting)

| Value | Output from the sample | What it preserves |
| --- | --- | --- |
| Stockholm meeting | `2024-10-27T02:30:00.1234567+02:00` or `2024-10-27T02:30:00.1234567+01:00` | Parse with the same named zone to recover the occurrence. |
| UTC instant | `2024-03-01T05:30:13.1234567Z` | Seven fractional digits round-trip through `Instant.Parse`. |
| Fixed offset | `+05:30` or `-00:00:01` | The sign and displacement down to one second. Zero displays as `Z`. |
| Duration | `1.02:03:04.1200000` | The invariant `c` format records days and ticks. Swedish short `g` displays the same interval as `1:2:03:04,12`. |

<a id="development-culture-formatting-foundation"></a>
<a id="numeric-formatting-and-parsing-development"></a>

## Formatting a local appointment

The same appointment displays as `2/29/2024 1:04:05.0000001 PM` in US English and `2024-02-29 13:04:05,0000001` in Swedish. The invariant `O` form, `2024-02-29T13:04:05.0000001`, retains the local fields and carries no offset. Use `TimeOfDayFormatter` with `t` when only the short clock is needed, such as `1:04 PM`. [Culture and calendar selection](/features/globalization/) · [Date and time formatters](/docs/text-numbers.html#localdatetimeformatter-development-after-preview-20)
