# Console

Use `Console` for programs that read from standard input and write to a terminal
or pipe. This greeting app reads one line and handles the end of input.

```raven
import System.*
import System.IO.*
import System.Optional.*

func Main() -> Result<(), TextReadError> {
    Console.Write("Name: ")
    let Some(name) = Console.ReadLine(128)? else {
        Console.WriteLine("End of input")
        return Ok(())
    }
    Console.WriteLine("Hello, " + name)
    return Ok(())
}
```

Enter `Ada` at the prompt and the program prints `Hello, Ada`.

<a id="input"></a>

## Reading input with Result and Optional

The [console-streams sample](/samples/console-streams.zip) writes `Name: ` and
calls `Console.ReadLine(128)`. The limit counts UTF-8 bytes. Here is what a
caller sees on the two output channels:

| Input | Standard output | Standard error |
| --- | --- | --- |
| `Ada` followed by LF | The prompt, then `Hello, Ada` | `Read one line` |
| EOF before any input | The prompt, then `End of input` | No diagnostic |
| Malformed UTF-8 | The prompt | `Could not read a UTF-8 line (maximum 128 bytes)` |

An empty line is a successful read of an empty string. The same sample then
writes `Hello, `. See [Optional, Result and propagation](/features/outcomes/#handling)
for the code that distinguishes a missing line from a read failure.

<a id="streams"></a>

## Text and byte streams

Use `Console.Out` for program output and `Console.Error` for diagnostics.
The greeting sample writes the greeting to one and its read diagnostic to
the other, flushing each writer. A caller can redirect the greeting without
also collecting the diagnostic. Use the writers when the application needs to
handle a write or flush failure as a `Result`.

`Console.In` shares a text cursor across reads. For byte-oriented programs,
`OpenStandardInput`, `OpenStandardOutput` and `OpenStandardError` expose
synchronous streams. Closing a wrapper leaves the process channel available.

## Configurable line endings

Readers consume the exact `NewLine` sequence and omit it from the returned
text. With the default LF delimiter, a CR immediately before LF remains in
the string. Set `NewLine` to `"\r\n"` when reading CRLF-delimited lines.
Writers append their configured delimiter in `WriteLine`.
[Line delimiter contract](/docs/console.html#configurable-line-delimiters-development)

## Displaying values

`Write` leaves the cursor on the same line. `WriteLine` appends the configured
delimiter. To align values or specify a format, use the
[composite formatting overloads](/features/strings/#composite-formatting).

<a id="key-input-development"></a>

## Key input

> **Preview availability** — Key input requires a development SDK and a supported POSIX terminal host.

To react to a keystroke immediately, open a scoped key reader. This example
requests Ctrl+C as input. Each read waits without echoing. The loop exits
when the C key arrives with the Control modifier:

```raven
{{CONSOLE_CTRL_C}}
```

`use` disposes the reader on return and restores terminal settings. A key
can have modifiers and an optional Unicode scalar. A grapheme may contain
several scalars. Open the key reader before starting text reads. Native key
input must run on the invocation entry thread.
[Key input and host limits](/docs/console.html#terminal-keys-development)

## Command-line arguments

Declare `Main(arguments: string[])` to receive the arguments supplied by the
caller. The array starts with the first application argument and can be empty.
`Environment.GetCommandLineArgs()` also includes the executable name.

<a id="limits"></a>
<a id="direction"></a>
<a id="future-work"></a>

## Behavior and limits

Console reads and writes are synchronous and can block. The default maximum
is 65,536 UTF-8 bytes per input line or output call. An output call’s budget
includes its newline. The host must provide the relevant standard-stream or
key-input capability.

## API reference

[Console](xref:System.Console) · [SyncTextReader](xref:System.IO.SyncTextReader) ·
[SyncTextWriter](xref:System.IO.SyncTextWriter) · [Console contracts and limits](/docs/console.html)
