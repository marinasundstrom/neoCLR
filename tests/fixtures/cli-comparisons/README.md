# Raven comparison fixtures

Comparisons.dll is extended CLI; native/Comparisons.dll is previous-compiler native
NEOX output of the same [source](../../../samples/metadata-forwarding/Comparisons.rvn).
Both use the host-primitive bootstrap. Tests preserve both artifacts and compare
Boolean values/locals in both engines. Separate ordinary CLI mutations check 0/1
arithmetic consumption without changing the Raven artifacts.
[Reproduction and hashes](../../../docs/validation/extended-cli-comparisons-20261114/README.md).
