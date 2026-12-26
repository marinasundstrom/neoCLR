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

## Existing value objects to consider

Future formatter adapters can live alongside the class-library types that own their display rules. Keep each type’s existing string entry points and share their rendering logic with its writer-based formatter. This work can proceed independently of a future Units library.

- **Money.** Pass the value’s stored Currency and Amount to the decimal currency renderer. Culture selects punctuation, symbol placement and direction marks. A Swedish display of USD must still show US dollars. Keep the existing default currency precision, explicit precision option and parameterless record display.
- **Duration.** Extract the existing tick decomposition into a shared writer path. Preserve the invariant constant form, the culture-sensitive separator in g/G, seven-digit precision and the full signed tick range. Compare both paths at zero and Int64.MinValue, and with Swedish fractional seconds.
