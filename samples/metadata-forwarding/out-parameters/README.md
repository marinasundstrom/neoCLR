# Ref/out across an assembly boundary

Compile Library.rvn as extended CLI, then compile Consumer.rvn against that image.
Consumer.Main returns 42 through out forwarding and an imported ref read.
Example.GenericMain returns 42 through local generic Copy<int>.

Both entry points execute in the interpreter and native engine. See
[validation](../../../docs/validation/cli-out-20261121/README.md) for commands and
remaining class-library migration work.
