# Architecture of neoCLR

Start here to follow a Raven program from source to a running application. A small HTTP server illustrates the layers: Raven compiles the request handler, neoCLR loads the application and its libraries, and the handler uses the networking library to write a response to a socket. [HTTP server example](../cases/http-server/)

## From source to execution

![Source, metadata, resolution, verification and execution pipeline](../architecture.svg)

1. Raven binds the source against the declarations in the referenced libraries and emits an assembly containing metadata and instruction bodies. The neoIL assembler also accepts hand-written instructions.
2. The loader resolves library references. The verifier checks the instructions and their use of types and signatures.
3. An execution engine runs the handler. The handler can now read request data and write the response.

To see what the compiler records, [inspect a compiled library](../metadata/). For the low-level instruction model, see [neoIL](../features/neoil/).

<a id="runtime-and-library-responsibilities"></a>

## Runtime layers

![Applications, library, managed execution, host services and operating system](../runtime-layers.svg)

While the server waits for a request, the networking library uses host services to read from the socket. The scheduler can run ready work while the read is pending. The garbage collector keeps reachable objects alive, including the state the handler needs when it resumes. [Tasks and suspension](../features/tasks/) · [Garbage collection](../features/gc/)

## Interpreted and native execution

The interpreter executes neoCLR instructions directly. The JIT compiles instructions into native code as part of running the program. AOT compiles and links a standalone executable ahead of time. That executable still uses runtime services for operations such as allocation and I/O.

Raven’s compiler and editor tooling run on .NET. The neoCLR interpreter can run compiled programs without a .NET installation. See [setup](../try/) for the SDK and [native compilation](../features/native-compilation/) for supported targets, JIT modes and AOT limits.

<a id="modules-organize-the-library"></a>
<a id="relationship-to.net"></a>

## Explore the platform

- [Modules](../features/modules/) shows how one Raven source file imports a declaration from another module and which assembly owns it.
- [neoCLR and .NET](../comparison/) compares the type system, libraries and execution model for developers coming from .NET.
- The [runtime architecture contract](https://github.com/marinasundstrom/neoCLR/blob/main/docs/architecture.md) covers implementation boundaries and runtime responsibilities.
