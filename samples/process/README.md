# Forward a command

Build ProcessDemo with a development bundle containing System.Diagnostics.Process.
Pass the executable and its arguments after the neoCLR runner's `--` separator.
For example, passing `-- dotnet --version` starts dotnet and prints its version
on the inherited standard output. The sample forwards its exit code. An OS signal
or launch failure prints a diagnostic and returns 1.

The [API guide](../../api-docs/process.md) describes command construction,
cancellation and handle ownership. The [qualification script](../../runtime/System.Diagnostics.Process/test/verify.py)
builds the sample and checks it against both execution engines.
