# Turn a sensor report into an acknowledgement

Read a JSON report from disk, then check the acknowledgement written beside
it. This archived Raven example uses its own JSON tree. For application
serialization with the class library, see [System.Data.Json](json.md).

## 1. Prepare the input

Open the [sample source](https://github.com/marinasundstrom/neoCLR/tree/1cd0ac8af8843328831308a6cfa230d67cece607/docs/experiments/file-transformer). To run it with the September 24 bridge snapshot (neoCLR `1cd0ac8`, Raven `02a292a`), work from `docs/experiments` in that revision. Create the input file:

```sh
mkdir reports
printf '%s' '{"station":"Café","readings":[21,22.5]}' > reports/report.json
```

## 2. Build and run the transformer

Use the matching Raven bridge bundle with `build/NeoCLR.Raven.props`,
`raven-sdk` and `lib/System.neoil`. Set `NeoCLRRoot` to its absolute path.
Run these commands from the same directory so the app finds `reports`:

```sh
export RavenSdkRoot="$NeoCLRRoot/raven-sdk"
dotnet msbuild file-transformer/FileTransformer.rvnproj
"$NeoCLRRoot/bin/neoclr" run file-transformer/bin/neoclr/Debug/App.neoil --system "$NeoCLRRoot/lib/System.neoil"
```

The program prints `Saved reply.json`. It checks that the first reading is an
integer and counts the readings; it does not calculate their average.

## 3. Inspect the reply and try a second save

```sh
cat reports/reply.json
```

```json
{"station":"Café","accepted":true,"count":2,"note":null}
```

Run the same neoCLR command again. It prints `Failed: AlreadyExists` and
preserves the first reply. The program validates the input before creating a
file. A later write failure can leave a partial reply. [File creation](storage-items.md) ·
[Stream ownership](streams.md)
