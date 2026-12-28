# Native libraries and foreign functions

A Raven program can import a function from a C library by naming its export
and declaring its native signature. In the [numbers sample](https://github.com/marinasundstrom/neoCLR/tree/main/docs/experiments/native-pointers/imports),
one C function lends Raven an address. A second reads the integer at that address.

> **Preview availability** — Use a matching development SDK. The typed pointer example below runs on the macOS ARM64 interpreter.

## Declare the native contract

The C library owns an integer initialized to `42`. Its address stays valid
after `get_number` returns because the integer has static storage:

```c
{{NATIVE_NUMBER_C}}
```

The Raven declarations give those exports local names. `NativeImport` identifies
the library and `EntryPoint` selects the exact C symbol:

```raven
{{NATIVE_NUMBER_IMPORTS}}
```

<a id="typed-pointers-in-development"></a>

## Typed pointers

`GetNumber()` returns a `Ptr<int>`. Raven can pass it directly to
`ReadNumber`, whose C implementation dereferences the pointer. The caller
checks for a null address before reading:

```raven
{{NATIVE_NUMBER_MAIN}}
```

Copying a `Ptr<int>` copies the address. In this example the library owns
the integer in static storage. The caller can read it and must leave it
allocated. [Typed pointers and ownership](/docs/typed-pointers.html)

## Run the sample

Set `NeoClrBundleRoot` to the absolute path of the matching SDK. From
`docs/experiments/native-pointers/imports`, build the dynamic library and the
Raven project, then run the program from that same directory so `./numbers`
resolves there:

```sh
{{NATIVE_NUMBER_RUN}}
```

The program prints `typed native import passed` after reading `42` and exits
with status zero. The sample project enables unsafe code for its native calls.

## Describe each value explicitly

Declare the ABI the library actually exports. For example, a C API that takes
a four-byte integer Boolean needs `NativeType.Bool32`. A one-byte Boolean
needs `Bool8`. For a string parameter, specify UTF-8 or UTF-16. The temporary
terminated buffer is valid during the call, and native code must neither retain
nor free it. Embedded NULs fault. [Marshalling and calling conventions](/docs/native-interop.html)

## Pass a Raven function to C

The callback fixture imports a C function that takes an `int (*)(int)` and
calls it with the supplied integer:

```raven
{{NATIVE_CALLBACK_IMPORT}}
```

```raven
{{NATIVE_CALLBACK_FUNCTION}}
```

C calls `AddOne(41)`, so `Apply` returns `42`. The interpreter keeps the callback
alive for this synchronous call on the calling thread. Native code must not
retain the callback for later use.
[Callback signatures and returned functions](/docs/native-interop.html#raven-callback-parameters-development-2026-10-22)

## Managed and native buffers

For a native allocation that the caller owns, use the library’s matching release
function. To transfer bytes between a tracked native allocation and a managed
span or memory window, the interpreter provides `NativeMemory.Copy`. It copies
the bytes and leaves ownership on each side unchanged.
[Buffer access, bounds and initialization requirements](/docs/native-interop.html#native-byte-copies)

<a id="development-native-execution"></a>
<a id="native-execution"></a>
<a id="scope-of-the-foundation"></a>
<a id="assembler-spelling"></a>

## Loading and limits

The runtime loads the library on first invocation. A missing library or symbol
faults. Use trusted native code: the loader cannot verify that an exported C
function really takes the parameters in the Raven declaration. A mismatched
signature or an expired pointer can crash the process.

The interpreter supports the typed pointer and callback examples above. The
opt-in macOS ARM64 scalar JIT and AOT profiles can call free C functions with
supported scalar and raw pointer signatures. Typed `Ptr<T>` imports, callbacks
and string marshalling are outside those profiles.
[ABI and execution-mode coverage](/docs/native-interop.html#qualified-transport-across-engines) ·
[Platform setup and tested signatures](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/aot-native-imports/README.md)

<a id="aot-libraries-callable-through-nativeimport"></a>
<a id="try-the-tested-export-sample"></a>
<a id="build-from-an-extracted-development-kit"></a>

## Call an exported Raven function from C

The [native build kit sample](https://github.com/marinasundstrom/neoCLR/tree/main/tools/native/samples/native-interop)
exports Raven functions with `NativeExport`. Its macOS ARM64 native-library
profile produces `libapp.dylib` and a C header, `app.h`. Here the library gives
the caller ownership of a new allocation:

```c
{{NATIVE_EXPORT_CONSUMER}}
```

The consumer allocates an integer initialized to `42`, writes `43`, reads it
back, and releases it through the same library. A successful run exits with
status zero. [Build kit commands and prerequisites](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-poc-bundle.md) ·
[Export ABI](/docs/native-interop.html#nativeexportattribute)

<a id="struct-layout-work-in-development"></a>
<a id="struct-layout-work"></a>

For struct parameters or generated Raven import declarations, check the
[supported layouts](/docs/native-interop.html#native-struct-layout-attributes)
and [import generation contract](/docs/native-interop.html#generated-raven-imports).
