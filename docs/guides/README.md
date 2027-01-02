# Build and debug a Raven application

1. [Install the neoCLR SDK](https://marinasundstrom.github.io/neoCLR/try/). Set up your shell and run the bundled Echo project to check your installation.
2. [Write and run a Raven program](https://marinasundstrom.github.io/neoCLR/raven/#shipping-project). Create `Main.rvn` and `raven.toml`, then use `neo run` to build and launch the app with the JIT.
3. [Reference a library](https://marinasundstrom.github.io/neoCLR/raven/project-references.html) when your app needs another project or a compiled assembly. For deployment, follow the [native compilation guide](https://marinasundstrom.github.io/neoCLR/features/native-compilation/).

## Debug and inspect

- [Start an interpreter debugger session](../debugger.md#start-a-session) to set breakpoints and step through managed instructions in the same process.
- [Inspect Neo IL and compiled metadata](../il-inspection.md) to examine instructions and signatures without running the program.

[More application guides](https://marinasundstrom.github.io/neoCLR/guides/) · [Contributor documentation](../README.md) · [Earlier preview workflows](../history/README.md#earlier-preview-workflows)
