# Native compilation

A Raven project can run from a compiled assembly or be built into an executable
for a specific operating system and processor. The choice determines where
compilation happens and which tools the person running the program needs.

<a id="jit-investigation"></a>

## Choose an execution mode

| What you want to do | Mode | What runs on the target |
| --- | --- | --- |
| Run a compiled assembly during development | JIT | The neoCLR host and matching native backend compile machine code for the host processor. |
| Check the assembly against the interpreter | Interpreter | The neoCLR host executes the instructions directly. |
| Distribute a supported app as a native executable | AOT | The executable contains the selected application code and runtime services and uses the target’s system libraries. |

> **Preview availability** — The native project examples use the matching development build kit. JIT bundles select JIT by default. AOT uses a separate build workflow.

## Build a native application

From the extracted macOS ARM64 native build kit, compile and run its console greeting:

```sh
python3 scripts/build-native-project.py \
  --project samples/hello/App.rvnproj --output ../hello-native
../hello-native/app
```

Use a new output directory. The first command builds the Raven assembly, lowers
its code and links the console executable. The second runs that executable,
which prints `Hello, Café 🌍`. Building requires Python, the compiler’s .NET SDKs
and Apple’s native build tools. The resulting program runs without installing
those tools or neoCLR on the target Mac.
[Build kit instructions and Windows workflow](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-poc-bundle.md)

## Keep application code asynchronous

Choose the HTTP profile for a server that needs sockets and a task pump.
The console profile used for the greeting supports synchronous console entry.
The HTTP sample can use an ordinary async entry point:

```raven
{{NATIVE_HTTP_ENTRY_SAMPLE}}
```

The host drives completions while the application awaits I/O.
[Follow a server request](/cases/http-server/)

## Retain metadata used dynamically

A call to a constructor names the code the compiler needs. A DI container
that discovers the constructor at runtime also needs its metadata. The native
DI sample includes this entry in its project retention file:

```json
{
  "schemaVersion": 1,
  "types": [
    {
      "name": "Examples.DependencyInjection.Greeter",
      "retain": ["constructors"]
    }
  ]
}
```

Place `<project>.retention.json` next to the `.rvnproj` file. Retain
`properties` for object mapping or `methods` for inspection. Annotated type
flows can supply some requirements automatically. The development JIT accepts
explicit roots through `--reflection-roots`.
[Project retention contract](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-retention.md)

<a id="development-lazy-jit"></a>

## Lazy JIT

> **Preview availability** — The opt-in lazy backend requires a source build newer than Preview 18.

Eager JIT prepares the selected methods before execution. With
`NEOCLR_JIT_LAZY=1`, verification still happens up front, but each method is
compiled on first call. Compare startup and first-request latency separately
when choosing between them. [Matched measurements](/benchmarks/http/)

<a id="development-default-method-inlining"></a>

## Default method inlining

JIT and AOT can inline small integer and Boolean leaf methods.
`MethodImplOptions.NoInlining` opts out. `AggressiveInlining` permits a larger
candidate while retaining the backend’s safety checks.
[Inlining contract and evidence](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/inlining-20261028/README.md)

<a id="development-http-platform-parity"></a>
<a id="coverage-baseline"></a>

## Qualified HTTP workloads

The kit provides console and HTTP profiles for macOS ARM64. The Windows x64
source-checkout workflow uses `windows-console` and `windows-http` with MSVC.
Check the profile for the host and services your app uses, particularly HTTPS.
[HTTP qualification and measurements](/benchmarks/http/)

<a id="measurements-and-comparisons"></a>

## Measured output and installation size

In the October 2026 macOS ARM64 measurement, the Unicode console greeting
produced a 94.96 KiB executable. The JSON object-mapping sample produced a
9.37 MiB executable with its retained mapping metadata. These sizes apply to
those two applications and build settings.
[Inputs, byte counts and dependencies](https://github.com/marinasundstrom/neoCLR/blob/main/benchmarks/native-size/macos-arm64-20261021.json)

### Build tools are a separate installation cost

The SDK and native build tools belong on the build machine. When comparing
deployment sizes, include the shared libraries and execution engine an assembly
requires. [Measurement method](https://github.com/marinasundstrom/neoCLR/blob/main/benchmarks/native-size/README.md)

<a id="current-caveats"></a>
<a id="development-follow-up-native-gc-lookup"></a>

## Current limits

The macOS ARM64 HTTP JSON qualification covered 2,055 selected methods with
a backend limit of 4,096. Check the limit for your backend before using that
measurement to size a larger application.

Runtime services and generic virtual dispatch have target-specific coverage.
Windows ARM64 is unqualified. AOT programs still allocate managed objects,
schedule work and wait for I/O. [Execution benchmarks](/benchmarks/execution/) ·
[Runtime architecture](/architecture/)

## Native interoperability direction

Calling a C library also requires a supported import signature, calling
convention and execution profile. The [native interop guide](/features/native-interop/)
shows which imports each profile can execute.
