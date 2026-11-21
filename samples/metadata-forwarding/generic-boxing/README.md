# Generic value boxing

Compile Consumer.rvn with the selected Object provider as described in
[validation](../../../docs/validation/cli-generic-boxing-20261121/README.md).
Main, Boolean, Floating and Owner return 42 in both engines. They cover boxing and
unboxing through method and declaring-type generic parameters.

EnumConsumer.rvn is a retained, unqualified reproducer to compile alongside
Consumer.rvn. With the split CLI-bootstrap core/Object-provider fixture, execution
fails the existing requirement that Object, ValueType and Enum have consistent
foundation ownership. Generic enum boxing itself is covered by the authored fixture;
this does not qualify that split Raven configuration or the full class library.
