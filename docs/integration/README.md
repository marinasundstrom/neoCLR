# Raven compiler and neoCLR integration

Use Raven `main` for compiler changes. It contains the C# seed and the self-built Raven compiler. To build an application with the released SDK, start with the [Raven and SDK guides](../guides/README.md).

## Change a compiler contract

| Task | Start here |
| --- | --- |
| Bind or lower a language feature for neoCLR | [Raven Runtime Contracts](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/runtime-contracts.md) describes how the compiler selects library contracts for a target. |
| Change emitted metadata or its interpretation | Read [Raven’s neoCLR emission guide](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/neoclr-extended-cli.md) alongside the [neoCLR metadata format](../metadata-format.md). |
| Work on a temporary CLI encoding | Consult the [compiler-side bridge contract](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/neoclr-cli-bridge.md) and the [neoCLR integration notes](../raven-cli-bridge.md) for what the encoding preserves and where it is interpreted. |

## Qualify the SDK editor

Run `bash scripts/check-shipping-editor.sh /path/to/sdk` with VS Code on PATH after extracting a candidate SDK. The check installs the packaged Raven extension into a fresh profile, checks Shipping’s mixed project layout and creates a TOML-only app using the installed `neo init --tests`.

The January 2 candidate with Raven `7bdbf42aa` and CLI 0.3.0 passed on macOS ARM64, Linux x64 and Windows x64. Before the first build, VS Code showed the signature of `Console.WriteLine` and navigated from `Greeting.Message()` in `src/Main.rvn` to its declaration in `src/Greeting.rvn` on line 2. `neo build` produced `bin/neoclr/Starter.dll`, `neo run` printed `Hello, Neo!` on the default JIT, and `neo test` reported one pass. Compare source targets by canonical file path because Windows can return the long spelling of the workspace path. [Linux qualification](https://github.com/marinasundstrom/neoCLR/actions/runs/53314668631/job/165113711759) · [Windows qualification](https://github.com/marinasundstrom/neoCLR/actions/runs/53316907146/job/165116453426)

For TOML starters, the candidate SDK supplies the same conventional test project to the language server and `neo test`. It references the application sources as a library and imports the installed testing framework. The editor opens this companion project in a temporary directory when a test file needs it. Authored suite projects take precedence.

With Raven `60d12db5e`, clean macOS ARM64, Linux x64 and Windows x64 installs passed the test-first check. Opening `test/GreetingTests.rvn` before building resolved `Assert.Equal`, navigated from `[Test]` to the SDK metadata and from `Greeting.Message()` to line 2 of `src/Greeting.rvn`. The app and test had zero editor errors. Shipping’s editor checks passed, and the starter built, printed `Hello, Neo!` and passed its test. [Linux result](https://github.com/marinasundstrom/neoCLR/actions/runs/53319373571/job/165128192431) · [Windows result](https://github.com/marinasundstrom/neoCLR/actions/runs/53319373571/job/165128192418)

## Verify the change across repositories

Follow [Raven’s compiler rebuild guide](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/api/compiler-rebuild.md) to check compiler parity. For a native metadata change, the [self-built Raven qualification](../validation/self-built-raven-main-20261230.md#repeating-the-native-check) shows how to compile the core and a consumer, then verify the result on the interpreter and JIT. The [Preview 26 clean-install results](../preview-26-release-notes.md#clean-install-results) record what shipped.

Record compiler-facing behavior and limitations in both repositories using the [integration workflow](../../AGENTS.md). Earlier importer instructions, bootstrap branches and porting evidence are listed in the [history index](../history/README.md#earlier-raven-integration).
