# Choosing a date and time type

Use `LocalDateTime` for a date and clock time without a zone, such as a
shop’s opening time on a particular day. Use `ZonedDateTime` for a particular
instant in a named time zone. Accept `DateTime` when callers can supply either.

```raven
public union DateTime(LocalDateTime | ZonedDateTime)
```

[LocalDateTime](xref:System.Time.LocalDateTime) carries civil Date and Time without a zone.
[ZonedDateTime](xref:System.Time.ZonedDateTime) retains an Instant, named TimeZone, civil
projection and actual TimeOffset. Values of either type implicitly convert to
[DateTime](xref:System.Time.DateTime). There are no nested Local/Offset wrapper cases.

| Member | Contract |
| --- | --- |
| `DateTime(LocalDateTime value)` | Activates the civil alternative. |
| `DateTime(ZonedDateTime value)` | Activates the resolved alternative. |
| `TryGetValue(out LocalDateTime value) -> bool` | Assigns only when the active alternative is civil. |
| `TryGetValue(out ZonedDateTime value) -> bool` | Assigns only when the active alternative is zoned. |
| `HasValue: bool` | False for the inactive zero/default union. |
| `Value: object?` | Boxed civil value or referenced zoned value; null when inactive. |
| `ToString() -> string` | Development after Preview 20 formats the active alternative using the current culture. The inactive default returns an empty string. |
| `ToString(format: string, culture: Culture) -> string` | Selects localized or invariant tick-precise output. |

See the [DateTimeFormatter reference](text-numbers.md#datetimeformatter-development-after-preview-20) for specifiers and offset handling.

Prefer type patterns to calling extraction members directly. The tested
[DateTime feature example](/features/time/) accepts both alternatives and shows named
zone mapping. This is a nominal Raven union, not .NET DateTime with a Kind flag.
