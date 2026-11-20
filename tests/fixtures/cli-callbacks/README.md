# Extended CLI callback fixtures

`Callbacks.dll` is Raven output from `samples/metadata-forwarding/CallbackConsumer.rvn`.
`Contracts.dll` and `report.json` come from the C# `--extended-callbacks` harness.
The report contains offsets for negative byte mutations; regenerate it with its
assembly, never edit offsets by hand. Existing `../cli-functions` fixtures supply
cross-assembly function signatures and the ordinary .NET comparison library.

[Reproduction, validation and hashes](../../../docs/validation/cli-callbacks-20261120/README.md).
