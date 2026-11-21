# Floating conversion persistence

Compile Consumer.rvn with Raven's neoCLR target, --extended-cli --library and the
matched --core-reference api-docs/reference/NeoCLR.CoreProbe.dll. Example.Main
returns 42 in both engines. Explicit casts keep the exercised conversions visible;
Raven may report that widening casts are unnecessary. Bits converts a runtime signed
integer to unsigned, preserving its bits before conversion to floating point.

See docs/validation/cli-to-float-20261121/README.md for validation and limitations.
