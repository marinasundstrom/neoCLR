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

An executable that starts and exits with code 1 produces an exit status. An
executable the system cannot find produces a launch failure. `Run` also
distinguishes a launch failure from an error while waiting. On Unix, a child
terminated by a signal reports its signal number.
[Run errors](/docs/api/System/Diagnostics/ProcessRunError/index.html)

## Manage a running child

Use `Process.Start(command)` to get an owned handle immediately. Its `Id`
identifies the child. `WaitForExit()` supports multiple observers, including
waits started before disposal. Cancelling one wait leaves the child running.
`Kill()` requests direct-child termination. `Dispose()` releases ownership,
allows a live child to finish and rejects new operations with `Closed`.
A cancelled `Run` requests termination and waits for cleanup. A token already
cancelled at entry prevents launch.

## Set the working directory and environment

To change a child’s working directory or environment, derive a new command
from the original. Relative paths resolve from the child’s working directory,
and bare executable names use its PATH. To run shell syntax, launch the shell
explicitly. [ProcessCommand options](/docs/api/System/Diagnostics/ProcessCommand/index.html)

## Execution support

The interpreter CLI and managed JIT provide the service. Interpreter embedders
opt in through `ExecutionOptions.child_processes`. AOT reports `Unavailable`.
The child inherits the host streams. Output capture and redirection are unsupported.
