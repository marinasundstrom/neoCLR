# Native compilation

`neo publish` turns a compiled assembly into a native executable for the selected platform. The executable includes its runtime support. Users can run it on the target platform without installing neoCLR or .NET. Ship any assets or native libraries your application uses alongside it.

## Run and publish Shipping

Shipping serves an HTML form and looks up the price of a parcel in PostgreSQL. With the [Preview 26 SDK](/try/#install) on your path, open `samples/web/shipping` in the [Preview 26 source tree](https://github.com/marinasundstrom/neoCLR/tree/v0.1.0-preview.26/samples/web/shipping). Use a local demo PostgreSQL server that accepts the sample’s loopback connection as `postgres` without a password. Create and seed its database once:

```sh
createdb -h 127.0.0.1 -U postgres shipping
psql -h 127.0.0.1 -U postgres -d shipping -v ON_ERROR_STOP=1 -f rates.sql
```

Start the project on the default JIT. The two arguments select the HTTP and database ports:

```sh
neo run -- 5081 5432
```

Open `http://127.0.0.1:5081/`, choose Sweden and enter 2.5 kg. The English form shows **SEK 120.00**. Stop the server with Ctrl+C.

To serve the same form from a native executable, publish the assembly that `neo run` just built. Copy the sample’s retention file beside the assembly so the publisher keeps the metadata Shipping uses through reflection. On GNU/Linux x64, run:

```sh
cp ShippingQuotes.retention.json bin/neoclr/
neo publish -r linux-x64 --profile http bin/neoclr/ShippingQuotes.dll
./bin/neoclr/publish/linux-x64/ShippingQuotes 5081 5432
```

Start the executable from the same sample directory so it can find its HTML, translations and static files. Refresh the form and submit the same parcel. The database, page and price are the same. On an Apple silicon Mac, substitute `osx-arm64` in the command and path. On Windows, publish from an x64 MSVC developer shell with `win-x64` and launch `ShippingQuotes.exe` from its output directory with the sample directory as the working directory.

In the release checks, median time from launching the native executable to receiving the first verified PostgreSQL quote was **0.35 seconds on macOS ARM64**, **0.41 seconds on Linux x64** and **1.35 seconds on Windows x64**. [Preview 26 results](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.26)

<a id="jit-investigation"></a>

## Choose an execution mode

| What you want to do | Mode | What runs on the target |
| --- | --- | --- |
| Run a compiled assembly during development | JIT | The neoCLR host and matching native backend compile machine code for the host processor. |
| Check the assembly against the interpreter | Interpreter | The neoCLR host executes the instructions directly. |
| Distribute a supported app as a native executable | Native compilation | The executable contains the selected application code and runtime services and uses the target’s system libraries. |

Preview 26 includes native console and HTTP publishing on macOS ARM64, GNU/Linux x64 and Windows x64. Publish on the target operating system with its native build tools installed.

## Build once, then run or publish

The Echo sample prints its command-line arguments. Raven builds the managed executable. Use the path printed by the compiler in the following commands. [Echo source and project](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli-arguments)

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

Echo prints the same two lines as a native executable. On GNU/Linux x64 use `neo publish -r linux-x64 bin/neoclr/Echo.dll`. On Windows use `neo publish -r win-x64 bin/neoclr/Echo.dll` in an x64 MSVC developer shell. Each command writes the executable under `publish/<RID>` beside the assembly. Use `-o <directory>` to choose another destination. Existing scripts can continue to use `neoclr publish`.
[Build kit instructions and Windows workflow](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-poc-bundle.md)

For a long development session, `neoclr App.dll --instructions 500000000` raises the JIT instruction budget. The default is 100 million instructions shared by the whole application invocation. A published native service has no VM instruction budget.

## Keep application code asynchronous

Choose the HTTP profile for a server that needs sockets and a task pump. On macOS ARM64, Linux x64 and Windows x64, the SDK publishes HTTP applications with paced garbage collection. The runtime spaces out collections during request handling and can collect sooner when an allocation needs space.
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
| GNU/Linux x64 (glibc) | Echo in the SDK with a C compiler and GNU binutils | Neo Web greeting with the SDK |
| Windows x64 | Echo in the SDK with MSVC | Neo Web greeting and PostgreSQL Shipping quotes with the SDK and MSVC |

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
