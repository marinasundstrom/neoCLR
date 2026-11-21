# Parameter arrays

Compile Consumer.rvn with Raven neoclr --extended-cli --library and the matched
--core-reference api-docs/reference/NeoCLR.CoreProbe.dll. Example.Main checks zero,
expanded and explicit-array calls and returns 42.

Compile Imported.rvn with the same options and --reference to that output.
Imported.Main verifies zero-argument and expanded calls across the assembly boundary.
Both consumers execute in interpreter and native tests. The compiler supplies an
ordinary array; the runtime calling convention does not change.
