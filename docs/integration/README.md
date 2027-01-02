# Raven compiler and neoCLR integration

Use Raven `main` for compiler changes. It contains the C# seed and the self-built Raven compiler. To build an application with the released SDK, start with the [Raven and SDK guides](../guides/README.md).

## Change a compiler contract

| Task | Start here |
| --- | --- |
| Bind or lower a language feature for neoCLR | [Raven Runtime Contracts](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/runtime-contracts.md) describes how the compiler selects library contracts for a target. |
| Change emitted metadata or its interpretation | Read [Raven’s neoCLR emission guide](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/neoclr-extended-cli.md) alongside the [neoCLR metadata format](../metadata-format.md). |
| Work on a temporary CLI encoding | Consult the [compiler-side bridge contract](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/neoclr-cli-bridge.md) and the [neoCLR integration notes](../raven-cli-bridge.md) for what the encoding preserves and where it is interpreted. |

## Qualify the SDK editor

The candidate extension discovers `raven.toml` and XML projects and opens them through Raven’s project evaluator. Run `bash scripts/check-shipping-editor.sh /path/to/sdk` to check Shipping’s mixed project layout and a fresh TOML application before its first build. Keep an authored suite project when it supplies references or compiler generators beyond the application manifest.

## Verify the change across repositories

Follow [Raven’s compiler rebuild guide](https://github.com/marinasundstrom/raven/blob/main/docs/compiler/api/compiler-rebuild.md) to check compiler parity. For a native metadata change, the [self-built Raven qualification](../validation/self-built-raven-main-20261230.md#repeating-the-native-check) shows how to compile the core and a consumer, then verify the result on the interpreter and JIT. The [Preview 26 clean-install results](../preview-26-release-notes.md#clean-install-results) record what shipped.

Record compiler-facing behavior and limitations in both repositories using the [integration workflow](../../AGENTS.md). Earlier importer instructions, bootstrap branches and porting evidence are listed in the [history index](../history/README.md#earlier-raven-integration).
