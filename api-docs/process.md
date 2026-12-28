# Running a child process (development)

Use `System.Diagnostics.Process` to launch a native executable with the host’s
standard input, output and error streams.

## Run a tool and forward its exit code

With `dotnet` on your path, this program prints the installed SDK version.
The child writes the version directly to standard output.

```raven
import System.*
import System.Concurrency.Tasks.*
import System.Diagnostics.*
import System.Result.*

async func Main() -> Task<int> {
    let command = ProcessCommand("dotnet", ["--version"])
    return match await Process.Run(command) {
        Ok(ProcessExit.Exited(let code)) => code
        Ok(ProcessExit.Signaled(_)) => 1
        Failure(_) => 1
    }
}
```

The parent forwards the child’s exit code. The [command-line forwarding
sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/process)
takes the executable and arguments from its caller. Each argument is a separate
string, so spaces in a file name survive the trip to the child.

## Handle a launch or wait failure

Launch and wait failures
use `ProcessStartError` on Start and `ProcessControlError` on WaitForExit and Kill. Run wraps the corresponding cause in `ProcessRunError.Start` or `ProcessRunError.Control`. A missing executable produces `Failure(ProcessStartError.ExecutableNotFound)` from Start. On Unix, signal termination carries
the signal number. Windows exit codes occupy the full 32-bit pattern of an `int`.

## Manage a running child

Use `Process.Start(command)` to get an owned handle immediately. Its `Id`
identifies the child. `WaitForExit()` supports multiple observers, including
waits started before disposal. Cancelling one wait leaves the child running.
`Kill()` requests direct-child termination. `Dispose()` releases ownership,
allows a live child to finish and rejects new operations with `Closed`.
A cancelled `Run` requests termination and waits for cleanup. A token already
cancelled at entry prevents launch.

## Set the working directory and environment

`ProcessCommand` snapshots its arguments. Each `WithWorkingDirectory`,
`WithEnvironmentVariable`, `WithoutEnvironmentVariable` and
`WithEmptyEnvironment` call returns another command. The effective child
environment supplies PATH for bare executable names. Relative paths resolve
against the child's working directory. Windows lookup supports executable
images with the .exe extension. To invoke a shell, supply it as the executable.

## Execution support

The interpreter CLI and managed JIT provide the service. Interpreter embedders
opt in through `ExecutionOptions.child_processes`. AOT reports `Unavailable`.
Waits poll the OS on the invocation timer queue at approximately 10 ms intervals.
Stream redirection and output capture are future work.
