# Borrowing a C address with System.Ptr<int>

[Main.rvn](Main.rvn) imports two functions from [numbers.c](numbers.c).
The first lends a pointer to a static 32-bit integer. The second reads it.
The C library owns the storage, so this caller must never free it. The
Raven value has no lifetime or const qualifier. Treat it as read-only here.

Set `NeoClrBundleRoot` to an absolute path to a matching development
bundle. Run from this directory so the library resolves relative to it.

```sh
# macOS. On Linux use cc -shared -fPIC numbers.c -o libnumbers.so
cc -dynamiclib numbers.c -o libnumbers.dylib
dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr --project "$PWD/Native.rvnproj"
core="$NeoClrBundleRoot/lib/System.Runtime.dll"
"$NeoClrBundleRoot/bin/neoclr" run bin/neoclr/TypedImports.dll --execution interpreter \
    --system "$NeoClrBundleRoot/lib/System.runtime.neox" --object-root "$core" --module "$core"
```

Expect `typed native import passed`. Only run trusted libraries. The compiler
cannot check a C export's actual signature or how long its storage lives.

## Development validation on macOS, 2026-12-20

The sample printed the expected line with the Raven main adapter
(`9adf033df`) and its port (tested on `893b1356f`, integrated as
`27db7e88a`). The interpreter used the System.Runtime build from the
[typed address migration](../README.md) at neoCLR `0296f5691`.
Disassembly showed the internal raw imports, a getter call before
`read_number` and a constructor call after `get_number`.

Separate probes rejected a Ptr<byte> argument to ReadNumber (RAV1503)
and an unrelated single-field struct import (NEOMETA003). Passing an
already freed tracked allocation faulted at the generated import call.
The [native buffer fixture](../../native-buffers/README.md) exercises the
managed allocation path. The native callback suite covers the existing
callback adapters.

All four native buffer cases and seven callback cases passed in the
interpreter. The API reference snapshot check passed.
