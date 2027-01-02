# neoCLR

[![CI](https://github.com/marinasundstrom/neoCLR/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/marinasundstrom/neoCLR/actions/workflows/ci.yml)

neoCLR is an experimental managed runtime and SDK for [Raven](https://marinasundstrom.github.io/raven/). Build command-line tools, web services and database-backed applications. During development, the JIT compiles methods on demand. For deployment, publish the same application as a native executable.

**Current release:** [Preview 26 announcement](https://marinasundstrom.github.io/neoCLR/blog/2027-01-02-preview-26.html) · [SDK downloads and release notes](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.26)

## Run your first app

[Install the Preview 26 SDK and set up your shell](https://marinasundstrom.github.io/neoCLR/try/) on macOS ARM64, GNU/Linux x64 or Windows x64. Preview 26 uses the .NET 10 SDK for its bundled Raven compiler. The Raven extension for VS Code uses .NET 11 to run its language server. Raven also builds its compiler for .NET 11, and work continues on bootstrapping Raven and moving its tools onto neoCLR.

To run a compiled assembly, users need only the matching neoCLR runtime and the application's files. A published native executable includes its runtime support and runs directly on the target platform without a separate neoCLR or .NET installation.

From the extracted SDK directory, run the bundled Echo project:

```sh
cd samples/cli-arguments
neo run -- "two words" café
```

Echo prints one argument per line:

```text
two words
café
```

Use `neo run --interpreter -- "two words" café` to try the same program with the interpreter. To start your own project, follow [Write and run a Raven program](https://marinasundstrom.github.io/neoCLR/raven/#shipping-project).

## Build a web service

The [Neo Web greeting sample](samples/web/hello/Main.rvn) maps `GET /hello/Ada` to a Raven function that returns `Hello, Ada!`. The [Shipping application](samples/web/shipping/) takes that further: it reads a parcel’s destination and weight from an HTML form, looks up the rate in PostgreSQL and returns a localized quote. Try Sweden and 2.5 kg to see **SEK 120.00**.

[Run Shipping with the JIT, then publish it as a native server](https://marinasundstrom.github.io/neoCLR/features/native-compilation/#run-and-publish-shipping) · [Browse the guides](https://marinasundstrom.github.io/neoCLR/guides/) · [API reference](https://marinasundstrom.github.io/neoCLR/docs/)

## Build and run a sample

If you’re working on the runtime itself, install Rust 1.85 or later and a native C toolchain for libffi. From the repository root, build and run the assembler’s hello-world sample:

```sh
cargo run --locked -- run examples/hello.neoil --execution interpreter
```

See the [developer documentation](docs/README.md), [platform roadmap](docs/platform-roadmap.md) and [changelog](CHANGELOG.md).

### Build the website

Follow the [website maintenance guide](website/README.md) to build the documentation locally and preview it.

## Experiments

**Integer range refinements.** The compiler and runtime experiment preserves a declared range such as `Percentage` across assemblies and validates writes through reflection. [Consumer sample](https://github.com/marinasundstrom/neoCLR/blob/experiment/refinement-types/docs/experiments/range-refinements/signatures/Consumer.rvn) · [neoCLR branch](https://github.com/marinasundstrom/neoCLR/tree/experiment/refinement-types) · [Raven branch](https://github.com/marinasundstrom/raven/tree/experiment/refinement-types)

[MIT license](LICENSE) · [Third-party notices](THIRD_PARTY_NOTICES.md)
