# First composable formatting API slice

Development design, 2026-12-26. The [Raven experiment](../experiments/composable-formatters/#checked-bulk-utf-8-copy) qualifies a shared UTF-8 destination and explicit formatter composition on the interpreter and macOS ARM64 JIT. The following signatures are proposed public contracts.

## Consumer contract

An application creates a writer over caller-owned byte storage. A formatter receives a value, validated options, an explicit Culture and the writer. Multiple writes append to the committed prefix. A caller can use the bytes directly or decode just the committed prefix when it needs a string.

```raven
let writer = FormatWriter(buffer)
if writer.TryFormat(distance, style, Culture.SwedishSweden, lengthFormatter) {
    Consume(buffer, writer.BytesWritten)
}
```

| Proposed member | Contract |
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

First qualify a library-defined numeric formatter and an application-defined Length formatter through the public generic interface on both engines. Exercise exact fit, empty writes, nested failure after a successful numeric write, retry, and two cultures. Measure guest allocations across generic dispatch as well as native copy costs. Keep options typed and validated before the hot path. The current capacity-only contract needs a Boolean. A future format-string parser can expose its own recoverable errors.

Use the measurements from that consumer to settle API names and ownership before layering convenience string production and formatter resolution. The explicit Culture already supplies the context needed by the first consumer.
