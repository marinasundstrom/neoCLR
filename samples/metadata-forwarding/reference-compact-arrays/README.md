# Compact reference-array import probe

Consumer.rvn compiles with Raven's neoCLR target and full extended core. The writer
still emits typed array operations. The metadata test command
`--compact-reference-array-raven INPUT.dll OUTPUT.dll` replaces this known sample's
five element operations with ldelem.ref/stelem.ref, retaining offsets with NOPs.
It is not a general-purpose assembly rewriter. Both engines return 42 from the
normalized assembly. See the validation record for configuration and commands.
