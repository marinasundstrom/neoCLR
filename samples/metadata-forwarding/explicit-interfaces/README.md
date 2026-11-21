# Explicit interface implementations

Compile Consumer.rvn with Raven neoclr --extended-cli --library and the matching
--core-reference api-docs/reference/NeoCLR.CoreProbe.dll. Example.Main and Example.Other
both return 42. Left.Read and Right.Read select different private implementations
even though the interface methods have the same name and signature.

The tested persistence uses local nongeneric interface MethodDefs in MethodImpl.
Constructed/imported interface declarations are separate migration work.
