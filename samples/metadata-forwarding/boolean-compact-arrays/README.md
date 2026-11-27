# Compact Boolean-array import probe

Compile Consumer.rvn with Raven's neoCLR target and extended full core. Normalize a
copy using metadata tests `--compact-byte-array-raven INPUT.dll OUTPUT.dll` to select
ldelem.u1/stelem.i1 for all six typed array operations. Both engines return 42.
The rewrite is only safe for this homogeneous probe; it is not a general optimizer.
Noncanonical storage bytes are tested separately by the authored .NET controls.
