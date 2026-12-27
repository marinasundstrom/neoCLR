# Reading numeric and date settings

`ReadSetting` calls the static parser selected by its fallback type. A missing
key returns the fallback. A present key uses the explicit culture and returns
the parser's associated `T::ParseError` if the value is malformed or out of range.

The sample reads a Swedish decimal price and then attempts to read 300 as
a byte. It then reads the Egyptian Arabic date `٢٠٢٤-٠٢-٢٩` using a Date fallback and prints it with invariant culture. The reader returns `NumberParseError` for numeric settings and `DateTimeParseError` for the date.

Output on both engines:

```text
12.50
Attempts must fit in a byte.
2024-02-29
```
