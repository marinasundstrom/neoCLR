# Native compilation

`neo publish` turns a compiled assembly into a native executable for the selected platform. You can run that executable without installing the neoCLR SDK.

<a id="jit-investigation"></a>

## Choose an execution mode

| What you want to do | Mode | What runs on the target |
| --- | --- | --- |
| Run a compiled assembly during development | JIT | The neoCLR host and matching native backend compile machine code for the host processor. |
| Check the assembly against the interpreter | Interpreter | The neoCLR host executes the instructions directly. |
| Distribute a supported app as a native executable | Native compilation | The executable contains the selected application code and runtime services and uses the target’s system libraries. |

> **Preview availability** — The native project examples use the matching development build kit. JIT bundles select JIT by default.

## Build once, then run or publish

The Echo sample prints its command-line arguments. With a current development SDK, Raven builds the managed executable. Use the path printed by the compiler in the following commands. [Echo source and project](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli-arguments)

```sh
neo build
neo bin/neoclr/Echo.dll -- "hello world" café
neoclr --interpreter bin/neoclr/Echo.dll -- "hello world" café
```

The first run uses the JIT. The second runs the same assembly through the interpreter. Everything after `--` goes to the application. An echo program that prints one argument per line will print `hello world` and `café` on separate lines.

Both engines find shared framework assemblies through `lib/bundle.json` in the installed SDK. Raven stages private libraries beside the assembly and records them in the [dependency manifest](/raven/project-references.html#run-from-a-relocated-directory).

To publish on an Apple silicon Mac, install the matching native build kit and Xcode command-line tools. Set `NEOCLR_NATIVE_BUILD_KIT` to the kit directory if installed separately.

```sh
neo publish -r osx-arm64 bin/neoclr/Echo.dll
bin/neoclr/publish/osx-arm64/Echo "hello world" café
```

Echo prints the same two lines when run as a native executable. With the Preview 25 macOS kit, use `neoclr publish` with the same arguments. Existing scripts can also use that spelling with the development SDK.

With an x64 development SDK that supports native compilation, publish the same assembly on GNU/Linux with `neoclr publish -r linux-x64 bin/neoclr/Echo.dll` or in a Windows x64 MSVC developer shell with `neoclr publish -r win-x64 bin/neoclr/Echo.dll`. Run `Echo` or `Echo.exe` from the corresponding `publish/<RID>` directory. Use `-o <directory>` to choose another destination. The published Preview 25 x64 SDKs provide JIT and interpreter execution.
[Build kit instructions and Windows workflow](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-poc-bundle.md)

For a long development session, `neoclr App.dll --instructions 500000000` raises the JIT instruction budget. The default is 100 million instructions shared by the whole application invocation. A published native service has no VM instruction budget.

## Keep application code asynchronous

Choose the HTTP profile for a server that needs sockets and a task pump. On macOS ARM64, Linux x64 and Windows x64, the development SDK publishes HTTP applications with paced garbage collection. The runtime spaces out collections during request handling and can collect sooner when an allocation needs space.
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
flows can supply some requirements automatically. The current development CLI accepts explicit roots with `--execution closed-jit --reflection-roots`.
[Project retention contract](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-retention.md)

<a id="development-lazy-jit"></a>

## JIT execution

In a current macOS ARM64 development bundle, run `neoclr app.dll` to start the JIT. It verifies the supplied assemblies before entry and prepares application methods when execution reaches them. Use `--execution closed-jit` to compare a fully linked native workload. Compare first response and warm requests separately in the [Shipping benchmarks](/benchmarks/lazy-jit/). Published previews retain the execution policy shipped with each release.

<a id="development-default-method-inlining"></a>
<a id="default-method-inlining"></a>
<a id="development-http-platform-parity"></a>
<a id="coverage-baseline"></a>
<a id="qualified-http-workloads"></a>
<a id="current-caveats"></a>
<a id="development-follow-up-native-gc-lookup"></a>
<a id="current-limits"></a>
<a id="native-interoperability-direction"></a>

## Choose a target profile

| Build host | Console app | HTTP service |
| --- | --- | --- |
| macOS ARM64 | Console profile in the kit | HTTP profile in the kit |
| GNU/Linux x64 (glibc) | Echo in the development SDK with a C compiler and GNU binutils | Neo Web greeting with the HTTP-enabled development SDK |
| Windows x64 | Echo in the development SDK with MSVC | Neo Web greeting and PostgreSQL Shipping quotes with the HTTP-enabled development SDK and MSVC |

Windows ARM64 has not been
verified. Before deploying a server, check the profile for the services you
use, especially [HTTPS](/features/web/#https-and-current-limits). If you call
a C library, check the [supported signatures and calling conventions](/features/native-interop/).

<a id="measurements-and-comparisons"></a>
<a id="measured-output-and-installation-size"></a>
<a id="build-tools-are-a-separate-installation-cost"></a>

## What to install on the target

Keep the SDK and compiler on the build machine. For a native executable,
include any shared libraries your app needs on the target. For a compiled
assembly, include the execution engine as well. Test the application on
a clean target with the files you plan to ship.

[Execution benchmarks](/benchmarks/execution/) · [HTTP workloads](/benchmarks/http/)
