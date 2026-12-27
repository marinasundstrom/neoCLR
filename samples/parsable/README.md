# Reading numeric settings

`ReadSetting` calls the static parser selected by its fallback type. A missing
key returns the fallback. A present key uses the explicit culture and returns
the parser's associated `T::Error` if the value is malformed or out of range.

The sample reads a Swedish decimal price and then attempts to read 300 as
a byte. Its output on the interpreter and JIT is:

```text
12.50
Attempts must fit in a byte.
```
