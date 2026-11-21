# Floating integer conversion fixtures

Generate FloatingConversions.dll with --extended-floating-conversions in the metadata
contract test executable. Its Main checks 96 Single/Double cases across all unchecked
integer destination opcodes. RavenFloatingConversions.dll comes from the corresponding
sample with --extended-cli --library and NeoCLR.CoreProbe.dll. See
`docs/validation/cli-floating-conversions-20261121/README.md` for controls and limits.
