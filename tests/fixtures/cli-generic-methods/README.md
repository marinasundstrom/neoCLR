# Generic method fixtures

Generated on 2026-11-21 by `ExtendedGenericMethodChecks` and Raven unified main
compiler source baseline `8b49fc998`, using the matching neoCLR metadata library.
The Raven source is `samples/metadata-forwarding/generic-methods/Consumer.rvn`.

GenericMethods contains ordinary CLI-compatible local generic methods, method-scoped
locals, forwarding, scalar instantiations and a direct instance call. StructuralGenericMethods
adds a tuple instantiation; RavenGenericMethods includes the equivalent Raven forwarding.
WrongOwner, InvalidMvar, WrongArity and NongenericTarget deliberately mutate metadata.

See `docs/validation/cli-generic-methods-20261121/README.md` for regeneration and scope.

The method-TypeSpec slice adds ldtoken T to Echo<T>, with explicit Int32/Double primitive
owners. InvalidTokenScope has an out-of-scope MVAR operand. The existing structural tuple
instantiation also exercises generic type-token specialization.
