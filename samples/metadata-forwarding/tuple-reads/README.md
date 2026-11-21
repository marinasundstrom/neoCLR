# Named tuple reads

Compile Consumer.rvn with Raven neoclr --extended-cli --library and the matching
--core-reference api-docs/reference/NeoCLR.CoreProbe.dll. Example.Main returns 42.
The source initializes a tuple with default and reads its named second element.
Tests also invoke Read with distinct elements (7, 42) in the interpreter.
Construction from tuple literals and tuple updates are separate persistence gaps.
