# Child processes

Design proposal, 2026-12-20. The first consumer is a neoCLR build tool that runs
another executable, reports its exit status, and occasionally needs its output.
The proposed namespace is `System.Diagnostics`. neoCLR already exposes the
[current process environment](../environment.md), asynchronous byte streams and
cancellable tasks. The API below proposes a new host service for launching
children. The signatures and examples are design sketches.

## Implementation status

The [development API](../../api-docs/process.md) implements `Start(command)`,
`Run` and `WaitForExit` with inherited streams. Selectable streams, pipes and
`Capture` below remain proposals.

## Three operations

| Operation | Return type | Who owns the child? |
| --- | --- | --- |
| `Process.Run(command, cancellationToken = default)` | `Task<Result<ProcessExit, ProcessError>>` | The operation launches, waits and releases the child. Standard streams are inherited. |
| `Process.Capture(command, maxBytesPerStream = 1048576, cancellationToken = default)` | `Task<Result<ProcessOutput, ProcessError>>` | The operation supplies EOF on stdin and drains stdout and stderr concurrently into separate byte arrays. |
| `Process.Start(command, streams = default)` | `Result<Process, ProcessError>` | The caller receives a disposable handle as soon as the OS accepts the launch. All three streams default to inheritance. |

For a build step that prints its own progress, the complete call is:

```raven
let command = ProcessCommand("dotnet", ["build", "My App.rvnproj"])
let status = (await Process.Run(command, token))?
```

For a tool that emits data, the caller retains stdout, stderr and the exit reason,
including on an ordinary nonzero exit:

```raven
let command = ProcessCommand("git", ["diff", "--", "notes for review.md"])
let output = (await Process.Capture(command, cancellationToken: token))?
match output.Exit {
    Exited(0) => ReadDiff(output.StandardOutput)
    Exited(let code) => ReportToolFailure(code, output.StandardError)
    Signaled(let signal) => ReportSignal(signal)
}
```

`ProcessExit` is a union with `Exited(code: int)` and `Signaled(signal: int)`.
The latter preserves POSIX signal termination. On Windows the integer retains
the native exit code's 32-bit pattern. `ProcessOutput` carries `Exit`,
`StandardOutput: byte[]` and `StandardError: byte[]`. Bytes preserve binary
output, line endings and invalid UTF-8. Consumers choose a decoder when the
tool's protocol calls for text.

## A reusable command

`ProcessCommand(executable: string, arguments: Sequence<string>)` snapshots
the ordered arguments. An empty sequence launches with no arguments. Entries
may be empty or contain spaces and quotes. The executable is supplied separately
and the host constructs argv[0]. Launch uses direct OS execution. Shell built-ins,
wildcards, pipelines and expansion require the caller to choose a shell as the
executable and supply its arguments explicitly.

The following methods return a new command. A command can be reused concurrently.

| Method | Meaning |
| --- | --- |
| `WithWorkingDirectory(path: string)` | Set the child's starting directory. The parent's current directory stays intact. |
| `WithEnvironmentVariable(name: string, value: string)` | Overlay one value. An empty string is a value. |
| `WithoutEnvironmentVariable(name: string)` | Remove one inherited or supplied name. |
| `WithEmptyEnvironment()` | Start from an empty environment and clear prior overlays. Subsequent calls can add entries. |

Each launch takes a snapshot of the host environment and working directory,
then applies the command's overrides. Variable names follow host casing rules.
Validation at launch lets immutable command construction remain infallible.
An empty executable, embedded NUL, an empty variable name or a name containing
`=` yields `InvalidCommand` before a child is created.

Resolve relative paths containing a directory separator against the child's
working directory. Resolve bare executable names using the child's effective
PATH, resolving relative PATH entries against that same directory. With PATH
absent, require a path. On Windows the backend must qualify native executable
lookup and argument quoting with an argv-echo fixture. Programs with their own
command-line parser can interpret the Windows command line differently. Batch
scripts require an explicit interpreter.

## Live pipes and lifetime

`ProcessStreams` independently selects `Inherit`, `Pipe` or `Null` for standard
input, output and error. The live handle exposes the child PID for diagnostics
and three optional stream properties. A piped stdin yields an
`OutputStream` for writing to the child. Piped stdout and stderr yield
`InputStream` values. Inherited and null endpoints yield `None`. Closing the
parent writer delivers EOF once buffered input has been consumed.

| Live operation | Contract |
| --- | --- |
| `WaitForExit(cancellationToken = default) -> Task<Result<ProcessExit, ProcessError>>` | Multiple waiters share one observed exit result. Each token cancels only its own wait. |
| `Kill() -> Result<unit, ProcessError>` | Request forced termination of the direct child. Calling this again or after observed exit succeeds. Await exit to confirm completion. |
| `Dispose()` | Close owned pipe endpoints and release the caller's handle. A running child continues and the host retains responsibility for eventual reaping. Repeated disposal is harmless. |

Waits registered before disposal can finish. New operations on a disposed handle
return `Closed`. The runtime uses launch-owned OS handles or an equivalent
race-safe child identity for termination. A PID alone can be reused. A child
that exits successfully may still have buffered output in its pipes. Live callers
that redirect both channels must read them concurrently while the child runs.

## Failures, cancellation and limits

A successful launch followed by exit code 1 yields `Ok(Exited(1))`. Failure to
launch a missing executable yields `Failure(ExecutableNotFound(...))`.
`ProcessError` should distinguish invalid command, missing executable, invalid
working directory, access denied, unavailable runtime service, closed handle,
capture limit exceeded, and OS failure. OS failures carry the operation and
native error code. Pipe reads and writes on a live handle use the existing
`StreamError` contract.

Cancellation uses the task's cancelled state. A pre-cancelled `Run` or
`Capture` launches nothing. Once either operation owns a child, cancellation
closes its pipes, requests termination and waits for direct-child cleanup before
settling. If termination itself fails, report that OS failure and retain host
reaping responsibility. A caller who wants to stop waiting while leaving the
child running uses `Start` and cancels `WaitForExit`.

The proposed capture default is **1 MiB per stream**, measured in bytes.
Exactly the limit succeeds. The first excess byte fails capture with the
offending stream and limit, followed by the same direct-child cleanup. A
negative limit is invalid. Success requires child exit and EOF on both streams.
A descendant can retain a pipe writer after the child exits, so cancellation
must interrupt pending pipe reads even then. Completion, cancellation and limit
failure settle the operation once. No ordering between stdout and stderr is
promised. For unbounded output, use `Start` and stream it.

## Precedents and implementation slices

.NET's argument-list API supports discrete arguments, and its .NET 11 API
reference describes a one-call text capture. Rust's reusable command builder
and separate status and output operations illustrate the same distinction
between a launch description and a running child. neoCLR keeps that distinction
and chooses bounded byte capture, explicit exit reasons, and its established
task and result conventions. The costs are explicit decoding and matching an
exit union when interpreting status. [ArgumentList](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.processstartinfo.argumentlist)
· [.NET capture API](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.runandcapturetextasync?view=net-11.0)
· [Rust Command](https://doc.rust-lang.org/std/process/struct.Command.html)
· [neoCLR async policy](../async-api-design.md)

1. **Launch and wait.** Introduce a host service for child execution, independently grantable from environment access. Share it between interpreter and JIT. Implement command snapshots, inherited streams, exit observation, direct-child termination, disposal and `Run`. Use a small fixture executable to verify argv boundaries, environment removal versus empty values, working directory, nonzero exit, competing waiters and cleanup. Qualify Windows and Unix lookup separately.
2. **Pipes and capture.** Add parent-owned pipe endpoints and bounded binary capture. Test simultaneous output larger than either pipe buffer, EOF on stdin, exactly-at-limit and one-byte-over output, cancellation during a blocked read, and a descendant retaining a writer. Check handle counts and POSIX reaping across repeated failure and cancellation.
3. **Additional conveniences.** Evaluate text capture, input payloads, graceful shutdown, process-tree control and pipelines against real consumers. Each needs its own encoding, ownership or platform contract.
