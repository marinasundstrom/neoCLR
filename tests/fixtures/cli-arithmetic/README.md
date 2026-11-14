# Raven extended CLI arithmetic

Arithmetic.dll is direct Raven compiler output from
[sample source](../../../samples/metadata-forwarding/Arithmetic.rvn), compiled
against the native System.Runtime core with --extended-cli --library.
No fixture bytes are hand-authored. Parameterized methods prevent constant folding.
Both-engine tests exercise ordinary results, operand order and wrapping boundaries;
malformed tests mutate copies only.

[Reproduction and source/artifact hashes](../../../docs/validation/extended-cli-arithmetic-20261114/README.md).
