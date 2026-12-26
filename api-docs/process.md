# Running a child process (development)

`System.Diagnostics.Process` launches a native executable with the host's standard input,
output and error streams. To run a command and wait for it, pass each argument as
a separate string. Empty strings, spaces and Unicode survive the trip to the child.

```raven
let command = ProcessCommand("dotnet", ["build", "My App.rvnproj"])
let result = await Process.Run(command)
return match result {
    Ok(ProcessExit.Exited(let code)) => code
    Ok(ProcessExit.Signaled(_)) => 1
    Failure(_) => 1
}
```

A nonzero exit is a successful observation of the child. Launch and wait failures
use `ProcessStartError` on Start and `ProcessControlError` on WaitForExit and Kill. Run wraps the corresponding cause in `ProcessRunError.Start` or `ProcessRunError.Control`. A missing executable produces `Failure(ProcessStartError.ExecutableNotFound)` from Start. On Unix, signal termination carries
the signal number. Windows exit codes occupy the full 32-bit pattern of an `int`.

Use `Process.Start(command)` to get an owned handle immediately. Its `Id`
identifies the child. `WaitForExit()` supports multiple observers, including
waits started before disposal. Cancelling one wait leaves the child running.
`Kill()` requests direct-child termination. `Dispose()` releases ownership,
allows a live child to finish and rejects new operations with `Closed`.
A cancelled `Run` requests termination and waits for cleanup. A token already
cancelled at entry prevents launch.

`ProcessCommand` snapshots its arguments. Each `WithWorkingDirectory`,
`WithEnvironmentVariable`, `WithoutEnvironmentVariable` and
`WithEmptyEnvironment` call returns another command. The effective child
environment supplies PATH for bare executable names. Relative paths resolve
against the child's working directory. Windows lookup supports executable
images with the .exe extension. To invoke a shell, supply it as the executable.

The interpreter CLI and managed JIT provide the service. Interpreter embedders
opt in through `ExecutionOptions.child_processes`. AOT reports `Unavailable`.
Waits poll the OS on the invocation timer queue at approximately 10 ms intervals.
Stream redirection and output capture are future work.

[Runnable forwarding sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/process)
