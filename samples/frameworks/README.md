# Testing and benchmarking with the development SDK

Set `NeoClrBundleRoot` to the extracted SDK directory that contains `lib` and
`sdk`. Copy either example project to a directory of your choice. Its two
project imports select the class libraries and the matching discovery plugin.
Both examples use generated registration with IDs derived from the methods.

From the copied testing project on macOS or Linux:

```sh
dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr --project Example.rvnproj \
  --run "$NeoClrBundleRoot/bin/neoclr" --execution interpreter -- --category smoke
```

From the benchmarking example, use the same command with guest arguments
`--list --trait area=arithmetic` to list both rows, or `'Sum(100)' 2 8 --timed`
to run the calibrated worker. On Windows use the same compiler assembly
and the SDK's `bin/neoclr.exe` runtime. The multi-process controller is in
`sdk/frameworks/benchmark-runner/runner.py` and accepts a prepared manifest.

For a metadata-discovered registry, set `NeoClrTestRegistry` or
`NeoClrBenchmarkRegistry` to the generated Raven file before compiling.
The corresponding SDK import selects that file. Omit the variable to use
single-pass compiler discovery.
