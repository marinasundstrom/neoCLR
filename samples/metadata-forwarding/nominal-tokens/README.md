# Nominal type handles

A minimal Raven bootstrap sample of `typeof` for the source-owned unit type, a class,
a struct and a constructed generic. Each entry returns 42 through the configured
TypeOf adapter, which stores RuntimeTypeHandle in a descriptor field. The explicit
ownership manifest selects the existing unit, primitive and TypeOf contracts.

`ldtoken` names ordinary TypeDef rows for nominal definitions and TypeSpec rows for
constructed types. Structural signatures continue to use TypeSpec. No Raven syntax
or type semantics change.

See [validation and reproduction](../../../docs/validation/cli-nominal-tokens-20261126/README.md)
for the matching compiler/metadata build and both execution engines. This bootstrap
fixture is not a complete System.Runtime library or a production TypeInfo implementation.
